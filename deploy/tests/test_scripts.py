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
        self.deploy = self.root / "deploy"
        shutil.copytree(SOURCE, self.deploy, ignore=shutil.ignore_patterns("state", ".env", "__pycache__"))
        self.env = os.environ.copy()
        self.env["COMMANDS"] = str(self.root / "commands.jsonl")
        result = self.run_script("configure.sh")
        self.assertEqual(result.returncode, 0, result.stderr)

    def run_script(self, name, *args):
        return subprocess.run(["bash", str(self.deploy / "scripts" / name), *args], env=self.env,
                              capture_output=True, text=True, timeout=30)

    def fake_commands(self):
        (self.deploy / "state/secrets/digitalocean.ini").write_text("dns_digitalocean_token = test-only\n")
        binaries = self.root / "bin"
        binaries.mkdir()
        podman = binaries / "podman"
        podman.write_text("""#!/usr/bin/env python3
import json, os, sys
a = sys.argv[1:]
with open(os.environ['COMMANDS'], 'a') as f: f.write(json.dumps(a)+'\\n')
if a == ['--version']: print('podman version 5.6.0')
if 'redis-cli' in a: print('PONG')
if 'psql' in a: print('t' if os.environ.get('EXISTING_SCHEMA') else 'f') if any('to_regclass' in x for x in a) else print('1')
if 'pg_dump' in a:
    if os.environ.get('FAIL_BACKUP'): sys.exit(9)
    print('test-dump')
if a and a[-1] == 'migrate' and os.environ.get('FAIL_MIGRATION'): sys.exit(7)
""")
        podman.chmod(0o755)
        for name, body in {"ss": "exit 0", "curl": "exit 0", "git": "echo test-revision"}.items():
            path = binaries / name
            path.write_text("#!/bin/sh\n" + body + "\n")
            path.chmod(0o755)
        self.env["PATH"] = str(binaries) + os.pathsep + self.env["PATH"]

    def commands(self):
        return [json.loads(line) for line in Path(self.env["COMMANDS"]).read_text().splitlines()]

    def test_configuration_preserves_secrets_on_a_second_run(self):
        env_file = self.deploy / ".env"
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
        self.assertEqual(len(list((self.deploy / "state/backups").glob("*.dump"))), 1)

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


if __name__ == "__main__":
    unittest.main()
