"""Local development tests; Python is not required on the deployment server."""

import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
import unittest


SOURCE = Path(__file__).resolve().parents[1]


class DeploymentTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.code = self.root / "code"
        self.deploy = self.code / "deploy"
        shutil.copytree(SOURCE, self.deploy, ignore=shutil.ignore_patterns("state", ".env", "__pycache__"))
        self.state = self.root / "persistent"
        (self.code / "storage/app").mkdir(parents=True)
        (self.code / "storage/app/.gitignore").write_text("*\n!.gitignore\n")
        self.env = os.environ.copy()
        self.env["UPTIME_STATE_DIR"] = str(self.state)
        self.env["COMMANDS"] = str(self.root / "commands.jsonl")
        result = self.run_script("configure.sh")
        self.assertEqual(result.returncode, 0, result.stderr)

    def run_script(self, name, *args, input_text=None):
        return subprocess.run(["bash", str(self.deploy / "scripts" / name), *args], env=self.env,
                              capture_output=True, text=True, input=input_text, timeout=30)

    def fake_commands(self):
        (self.state / "secrets/digitalocean.ini").write_text("dns_digitalocean_token = test-only\n")
        binaries = self.root / "bin"
        binaries.mkdir()
        podman = binaries / "podman"
        podman.write_text("""#!/usr/bin/env python3
import json, os, subprocess, sys
a = sys.argv[1:]
with open(os.environ['COMMANDS'], 'a') as f: f.write(json.dumps(a)+'\\n')
if a == ['--version']: print('podman version 5.6.0')
if a[:2] == ['volume', 'inspect']:
    print(os.path.join(os.environ['FAKE_VOLUMES'], a[-1]))
if a[:1] == ['unshare']:
    if a[1] == 'chown': sys.exit(0)
    if a[1] == 'cp' and os.environ.get('FAIL_COPY'): sys.exit(8)
    sys.exit(subprocess.run(a[1:]).returncode)
if 'redis-cli' in a: print('PONG')
if 'psql' in a:
    if any('to_regclass' in x for x in a): print('t' if os.environ.get('EXISTING_SCHEMA') else 'f')
    elif any('monitors:' in x for x in a):
        suffix = '3' if os.environ.get('FAIL_COUNTS') and any(x.endswith('/compose.yaml') for x in a) else '2'
        print('channels:1\\nmonitors:6\\nusers:' + suffix)
    else: print('1')
if 'pg_dump' in a:
    if os.environ.get('FAIL_BACKUP'): sys.exit(9)
    print('test-dump')
if a and a[-1] == 'migrate' and os.environ.get('FAIL_MIGRATION'): sys.exit(7)
if '--check' in a and os.environ.get('FAIL_CERT_CHECK'): sys.exit(8)
if 'up' in a and 'app' in a and os.environ.get('FAIL_SWITCH'):
    marker = os.environ['COMMANDS'] + '.failed'
    if not os.path.exists(marker):
        open(marker, 'w').close()
        sys.exit(9)
""")
        podman.chmod(0o755)
        for name, body in {"ss": "exit 0", "curl": "exit 0", "git": "echo test-revision",
                           "id": 'if [ "$1" = -un ]; then echo crossmedia; else echo 1000; fi'}.items():
            path = binaries / name
            path.write_text("#!/bin/sh\n" + body + "\n")
            path.chmod(0o755)
        self.env["PATH"] = str(binaries) + os.pathsep + self.env["PATH"]

    def commands(self):
        return [json.loads(line) for line in Path(self.env["COMMANDS"]).read_text().splitlines()]

    def legacy_installation(self):
        self.fake_commands()
        (self.state / ".env").rename(self.deploy / ".env")
        legacy = self.deploy / "state"
        legacy.mkdir()
        for name in ("secrets", "logs", "backups"):
            (self.state / name).rename(legacy / name)
        (legacy / "backups/old.dump").write_text("previous-backup")
        shutil.rmtree(self.state)
        volumes = self.root / "volumes"
        self.env["FAKE_VOLUMES"] = str(volumes)
        for role in ("postgres", "redis", "storage", "letsencrypt", "acme-work", "acme-logs", "reload"):
            volume = volumes / f"crossmedia-ssl-monitoring_{role}"
            volume.mkdir(parents=True)
            (volume / "data").write_text(f"original-{role}")
            (volume / "alias").symlink_to("data")
        return legacy, volumes

    def test_existing_installation_keeps_using_its_original_volumes_before_migration(self):
        self.legacy_installation()
        result = self.run_script("compose.sh", "ps")
        self.assertEqual(result.returncode, 0, result.stderr)
        command = self.commands()[-1]
        self.assertIn(str(self.deploy / "compose.legacy.yaml"), command)
        self.assertIn(str(self.deploy / ".env"), command)
        self.assertFalse(self.state.exists())

    def test_storage_check_neither_stops_services_nor_creates_the_destination(self):
        self.legacy_installation()
        result = self.run_script("migrate-storage.sh", "--check")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(self.state.exists())
        self.assertFalse(any("stop" in args or "up" in args or "cp" in args for args in self.commands()))

    def test_storage_migration_preserves_data_and_secrets_and_archives_private_source_files(self):
        legacy, volumes = self.legacy_installation()
        old_env = (self.deploy / ".env").read_bytes()
        result = self.run_script("migrate-storage.sh", "--apply")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.state / ".env").read_bytes(), old_env)
        self.assertEqual((self.state / "backups/old.dump").read_text(), "previous-backup")
        self.assertEqual((self.state / "postgres/data").read_text(), "original-postgres")
        self.assertEqual((self.state / "app-storage/data").read_text(), "original-storage")
        self.assertTrue((self.state / "letsencrypt/alias").is_symlink())
        self.assertTrue((volumes / "crossmedia-ssl-monitoring_postgres/data").exists())
        self.assertFalse((self.deploy / ".env").exists())
        self.assertFalse(legacy.exists())
        archives = list((self.state / "migrations").iterdir())
        self.assertEqual(len(archives), 1)
        self.assertEqual((archives[0] / "legacy-code/.env").read_bytes(), old_env)
        self.assertEqual((archives[0] / "counts-before.txt").read_bytes(), (archives[0] / "counts-after.txt").read_bytes())
        commands = self.commands()
        copied = [i for i, args in enumerate(commands) if args[:2] == ["unshare", "cp"]]
        stopped = next(i for i, args in enumerate(commands) if args[-3:] == ["stop", "postgres", "redis"])
        self.assertEqual(len(copied), 7)
        self.assertLess(stopped, min(copied))
        self.assertFalse(any("build" in args or "rm" in args or "down" in args for args in commands))

    def test_failed_storage_copy_restarts_original_services_and_retains_original_files(self):
        self.legacy_installation()
        self.env["FAIL_COPY"] = "1"
        result = self.run_script("migrate-storage.sh", "--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.deploy / ".env").exists())
        self.assertTrue((self.state / ".migration-failed").exists())
        self.assertFalse((self.state / ".env").exists())
        last = self.commands()[-1]
        self.assertIn(str(self.deploy / "compose.legacy.yaml"), last)
        self.assertIn("up", last)

    def test_failed_record_check_restores_original_services_and_helpers_select_original_volumes(self):
        self.legacy_installation()
        self.env["FAIL_COUNTS"] = "1"
        result = self.run_script("migrate-storage.sh", "--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.deploy / ".env").exists())
        self.assertTrue((self.state / ".migration-failed").exists())
        self.assertTrue((self.state / ".env").exists())
        result = self.run_script("compose.sh", "ps")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(str(self.deploy / "compose.legacy.yaml"), self.commands()[-1])

    def test_existing_destination_is_rejected_before_stopping_any_service(self):
        self.legacy_installation()
        (self.state / "postgres").mkdir(parents=True)
        (self.state / "postgres/unknown").write_text("keep")
        result = self.run_script("migrate-storage.sh", "--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.state / "postgres/unknown").read_text(), "keep")
        self.assertFalse(any("stop" in args for args in self.commands()))

    def test_configuration_preserves_secrets_on_a_second_run(self):
        env_file = self.state / ".env"
        before = env_file.read_bytes()
        result = self.run_script("configure.sh")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(before, env_file.read_bytes())
        self.assertEqual(stat.S_IMODE(env_file.stat().st_mode), 0o600)

    def test_migration_finishes_before_the_web_and_workers_start(self):
        self.fake_commands()
        result = self.run_script("deploy.sh")
        self.assertEqual(result.returncode, 0, result.stderr)
        commands = self.commands()
        migration = next(i for i, args in enumerate(commands) if args[-1:] == ["migrate"])
        serving = next(i for i, args in enumerate(commands) if args[-3:] == ["app", "worker", "scheduler"] and "up" in args)
        self.assertLess(migration, serving)
        self.assertTrue(all("down" not in args for args in commands))

    def test_a_failed_migration_leaves_serving_processes_stopped(self):
        self.fake_commands()
        self.env["FAIL_MIGRATION"] = "1"
        result = self.run_script("deploy.sh")
        self.assertNotEqual(result.returncode, 0)
        commands = self.commands()
        self.assertTrue(any("stop" in args and "app" in args for args in commands))
        self.assertFalse(any("up" in args and "app" in args for args in commands))

    def test_existing_database_is_backed_up_before_migration_even_when_initially_stopped(self):
        self.fake_commands()
        self.env["EXISTING_SCHEMA"] = "1"
        result = self.run_script("deploy.sh")
        self.assertEqual(result.returncode, 0, result.stderr)
        commands = self.commands()
        backup = next(i for i, args in enumerate(commands) if "pg_dump" in args)
        migration = next(i for i, args in enumerate(commands) if args[-1:] == ["migrate"])
        self.assertLess(backup, migration)
        self.assertEqual(len(list((self.state / "backups").glob("*.dump"))), 1)

    def test_failed_backup_prevents_migration(self):
        self.fake_commands()
        self.env.update(EXISTING_SCHEMA="1", FAIL_BACKUP="1")
        result = self.run_script("deploy.sh")
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(any(args[-1:] == ["migrate"] for args in self.commands()))

    def test_skip_build_reuses_the_local_image_and_continues_migration(self):
        self.fake_commands()
        result = self.run_script("deploy.sh", "--skip-build")
        self.assertEqual(result.returncode, 0, result.stderr)
        commands = self.commands()
        self.assertTrue(any(args[:2] == ["image", "exists"] for args in commands))
        self.assertFalse(any("build" in args for args in commands))
        self.assertTrue(any(args[-1:] == ["migrate"] for args in commands))
        self.assertTrue(any("up" in args and "app" in args for args in commands))

    def legacy_configuration(self):
        path = self.state / ".env"
        path.write_text(path.read_text().replace("https://uptime.cross-media.es:8501", "https://ssl-monitoring.cross-media.es:8501"))
        return path.read_bytes()

    def test_domain_switch_preserves_secrets_and_uses_the_existing_image(self):
        self.fake_commands()
        before = self.legacy_configuration()
        result = self.run_script("switch-domain.sh", "uptime.cross-media.es")
        self.assertEqual(result.returncode, 0, result.stderr)
        expected = before.replace(b"https://ssl-monitoring.cross-media.es:8501", b"https://uptime.cross-media.es:8501")
        actual_lines = (self.state / ".env").read_bytes().splitlines()
        self.assertEqual(sorted(actual_lines), sorted(expected.splitlines()))
        backups = list((self.state / "domain-changes").glob("*.env"))
        self.assertEqual(len(backups), 1)
        self.assertEqual(backups[0].read_bytes(), before)
        commands = self.commands()
        self.assertFalse(any("build" in args or "migrate" in args for args in commands))
        validation = next(i for i, args in enumerate(commands) if "--check" in args)
        serving = next(i for i, args in enumerate(commands) if "up" in args and "app" in args)
        self.assertLess(validation, serving)

    def test_failed_certificate_validation_does_not_switch_domain(self):
        self.fake_commands()
        before = self.legacy_configuration()
        self.env["FAIL_CERT_CHECK"] = "1"
        result = self.run_script("switch-domain.sh", "uptime.cross-media.es")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.state / ".env").read_bytes(), before)
        self.assertFalse(any("up" in args for args in self.commands()))

    def test_failed_switch_restores_the_original_configuration(self):
        self.fake_commands()
        before = self.legacy_configuration()
        self.env["FAIL_SWITCH"] = "1"
        result = self.run_script("switch-domain.sh", "uptime.cross-media.es")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.state / ".env").read_bytes(), before)
        self.assertIn("Configuración anterior restaurada", result.stdout)

    def test_invalid_domain_never_changes_configuration_or_runs_containers(self):
        self.fake_commands()
        before = self.legacy_configuration()
        result = self.run_script("switch-domain.sh", "invalid.example/other")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.state / ".env").read_bytes(), before)
        self.assertFalse(Path(self.env["COMMANDS"]).exists())

    def test_new_certificate_can_be_prepared_while_the_old_url_stays_active(self):
        self.fake_commands()
        before = self.legacy_configuration()
        result = self.run_script("certificate.sh", "issue", "--domain", "uptime.cross-media.es", input_text="operator@example.test\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.state / ".env").read_bytes(), before)
        self.assertTrue(any("--cert-name" in args and "uptime.cross-media.es" in args for args in self.commands()))

    @unittest.skipUnless(shutil.which("envsubst"), "envsubst is supplied by the Nginx image")
    def test_nginx_template_changes_only_domain_and_preserves_request_variables(self):
        template = (self.deploy / "nginx/default.conf.template").read_text()
        for domain in ("ssl-monitoring.cross-media.es", "uptime.cross-media.es"):
            env = self.env.copy()
            env["APP_DOMAIN"] = domain
            result = subprocess.run(["envsubst", "${APP_DOMAIN}"], input=template, env=env,
                                    capture_output=True, text=True, check=True)
            self.assertIn(f"server_name {domain};", result.stdout)
            self.assertIn(f"/etc/letsencrypt/live/{domain}/fullchain.pem", result.stdout)
            self.assertIn("proxy_set_header Host $http_host;", result.stdout)
            self.assertIn("proxy_set_header X-Forwarded-For $remote_addr;", result.stdout)


if __name__ == "__main__":
    unittest.main()
