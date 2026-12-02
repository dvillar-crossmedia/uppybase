import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import { CodeField } from '@/components/code-field';
import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { t } from '@/lib/i18n';

export default function TwoFactorChallenge() {
    const [recovery, setRecovery] = useState(false);

    return (
        <AuthLayout
            title={t('security.challenge.title')}
            description={recovery ? t('security.challenge.recoveryDescription') : t('security.challenge.description')}
        >
            <Head title={t('security.challenge.title')} />
            <Form action="/two-factor-challenge" method="post" resetOnError={['code']} className="grid gap-5">
                {({ errors, processing }) => (
                    <>
                        {recovery ? (
                            <Field
                                key="recovery"
                                name="code"
                                label={t('security.challenge.recoveryCode')}
                                error={errors.code}
                                autoComplete="off"
                                spellCheck={false}
                                className="font-mono"
                                autoFocus
                                required
                            />
                        ) : (
                            <CodeField
                                key="app"
                                name="code"
                                label={t('security.challenge.code')}
                                error={errors.code}
                                autoFocus
                                required
                            />
                        )}
                        <Button type="submit" disabled={processing}>
                            {t('security.challenge.submit')}
                        </Button>
                        <div className="flex flex-wrap items-center justify-between gap-2 text-sm">
                            <button
                                type="button"
                                onClick={() => setRecovery(!recovery)}
                                className="text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
                            >
                                {recovery ? t('security.challenge.useApp') : t('security.challenge.useRecovery')}
                            </button>
                            <Link
                                href="/login"
                                className="text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
                            >
                                {t('security.challenge.back')}
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
