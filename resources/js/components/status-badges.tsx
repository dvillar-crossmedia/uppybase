import { CopyField } from '@/components/copy-field';
import { Section } from '@/components/section';
import { t } from '@/lib/i18n';
import type { StatusBadges as Badges } from '@/types';

interface Props {
    badges: Badges;
    published: boolean;
}

/** The addresses of a page's badges, each next to the image it serves right now. */
export function StatusBadges({ badges, published }: Props) {
    const pageUrl = badges.page.replace(/\/badge\.svg$/, '');

    return (
        <Section title={t('statusPages.badges.title')} description={t('statusPages.badges.description')}>
            {!published && <p className="text-sm text-muted-foreground">{t('statusPages.badges.unpublished')}</p>}

            <div className="grid gap-2">
                <div className="flex items-center gap-3">
                    <span className="text-sm font-medium">{t('statusPages.badges.page')}</span>
                    {published && <img src={badges.page} alt="" height={20} />}
                </div>
                <CopyField value={badges.page} />
                <span className="text-xs text-subtle">{t('statusPages.badges.markdown')}</span>
                <CopyField value={`[![Status](${badges.page})](${pageUrl})`} />
            </div>

            {badges.monitors.length > 0 && (
                <details>
                    <summary className="cursor-pointer text-sm font-medium">{t('statusPages.badges.monitors')}</summary>
                    <ul className="mt-3 grid gap-3">
                        {badges.monitors.map((monitor) => (
                            <li key={monitor.url} className="grid gap-2">
                                {published ? (
                                    <img
                                        src={monitor.url}
                                        alt={monitor.name}
                                        height={20}
                                        className="justify-self-start"
                                    />
                                ) : (
                                    <span className="text-sm">{monitor.name}</span>
                                )}
                                <CopyField
                                    value={monitor.url}
                                    label={t('statusPages.badges.copy', { name: monitor.name })}
                                />
                            </li>
                        ))}
                    </ul>
                </details>
            )}

            <p className="text-sm text-muted-foreground">{t('statusPages.badges.labelHint')}</p>
        </Section>
    );
}
