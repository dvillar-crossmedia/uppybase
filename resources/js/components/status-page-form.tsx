import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field } from '@/components/field';
import { Section } from '@/components/section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { keepErrorsInView } from '@/lib/form';
import { t } from '@/lib/i18n';
import type { MonitorOption, StatusPageFormData } from '@/types';

interface Props {
    page: StatusPageFormData;
    monitors: MonitorOption[];
    appHost: string;
    submitLabel: string;
}

export function StatusPageForm({ page, monitors, appHost, submitLabel }: Props) {
    const form = useForm<StatusPageFormData>({
        ...page,
        description: page.description ?? '',
        custom_domain: page.custom_domain ?? '',
    });
    const { data, errors } = form;
    const domain = data.custom_domain?.trim().toLowerCase();

    function submit(event: FormEvent) {
        event.preventDefault();

        if (page.id) {
            form.put(`/status-pages/${page.id}`, keepErrorsInView);
        } else {
            form.post('/status-pages', keepErrorsInView);
        }
    }

    function rename(name: string) {
        // The address follows the name until someone edits it by hand; existing pages keep theirs.
        const follows = !page.id && data.slug === slugify(data.name);

        form.setData({ ...data, name, slug: follows ? slugify(name) : data.slug });
    }

    function toggle(id: string, checked: boolean) {
        form.setData(
            'monitor_ids',
            checked ? [...data.monitor_ids, id] : data.monitor_ids.filter((existing) => existing !== id),
        );
    }

    return (
        <form onSubmit={submit} className="grid gap-6">
            <Section title={t('statusPages.form.details')}>
                <Field
                    name="name"
                    label={t('statusPages.form.name')}
                    placeholder={t('statusPages.form.namePlaceholder')}
                    value={data.name}
                    error={errors.name}
                    onChange={(event) => rename(event.target.value)}
                />
                <div className="relative">
                    <Field
                        name="slug"
                        label={t('statusPages.form.slug')}
                        hint={t('statusPages.form.slugHint')}
                        value={data.slug}
                        error={errors.slug}
                        onChange={(event) =>
                            form.setData('slug', event.target.value.toLowerCase().replace(/[^a-z0-9-]+/g, '-'))
                        }
                        className="pl-[4.9rem] font-mono"
                    />
                    <span className="pointer-events-none absolute top-[2.05rem] left-3 font-mono text-sm text-subtle">
                        /status/
                    </span>
                </div>
                <Field
                    name="description"
                    label={t('statusPages.form.description')}
                    hint={t('statusPages.form.descriptionHint')}
                    value={data.description ?? ''}
                    error={errors.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                />
                <div className="flex items-start gap-2">
                    <Checkbox
                        id="published"
                        checked={data.published}
                        onCheckedChange={(checked) => form.setData('published', checked === true)}
                        className="mt-0.5"
                    />
                    <div className="grid gap-1">
                        <Label htmlFor="published">{t('statusPages.form.published')}</Label>
                        <p className="text-sm text-muted-foreground">{t('statusPages.form.publishedHint')}</p>
                    </div>
                </div>
            </Section>

            <Section title={t('statusPages.form.monitors')} description={t('statusPages.form.monitorsHint')}>
                {monitors.length === 0 ? (
                    <p className="text-sm text-muted-foreground">{t('statusPages.form.noMonitors')}</p>
                ) : (
                    <ul className="grid gap-1">
                        {monitors.map((monitor) => (
                            <li key={monitor.id}>
                                <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent">
                                    <Checkbox
                                        checked={data.monitor_ids.includes(monitor.id)}
                                        onCheckedChange={(checked) => toggle(monitor.id, checked === true)}
                                    />
                                    <span className="text-sm font-medium">{monitor.name}</span>
                                    <span className="font-mono text-xs text-subtle">
                                        {t(`monitors.kind.${monitor.kind}`)}
                                    </span>
                                </label>
                            </li>
                        ))}
                    </ul>
                )}
            </Section>

            <Section title={t('statusPages.domain.title')} description={t('statusPages.domain.description')}>
                <Field
                    name="custom_domain"
                    label={t('statusPages.domain.label')}
                    placeholder={t('statusPages.domain.placeholder')}
                    hint={t('statusPages.domain.hint')}
                    value={data.custom_domain ?? ''}
                    error={errors.custom_domain}
                    onChange={(event) => form.setData('custom_domain', event.target.value)}
                    autoCapitalize="none"
                    spellCheck={false}
                    className="font-mono"
                />
                {domain && (
                    <div className="grid gap-3 rounded-lg border bg-background p-4 text-sm">
                        <p>
                            {t('statusPages.domain.address')}{' '}
                            <span className="font-mono font-medium break-all">https://{domain}</span>
                        </p>
                        <div className="grid gap-1.5 text-muted-foreground">
                            <p className="font-medium text-foreground">{t('statusPages.domain.setupTitle')}</p>
                            <p>{t('statusPages.domain.dns', { host: appHost })}</p>
                            <p>{t('statusPages.domain.tls')}</p>
                            <p>{t('statusPages.domain.fallback', { path: `/status/${data.slug}` })}</p>
                        </div>
                    </div>
                )}
            </Section>

            <div className="flex items-center justify-end gap-2">
                <Button variant="ghost" asChild>
                    <Link href="/status-pages">{t('statusPages.cancel')}</Link>
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}

function slugify(text: string): string {
    return text
        .toLowerCase()
        .normalize('NFKD')
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}
