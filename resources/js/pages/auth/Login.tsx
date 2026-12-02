import { Form, Head } from '@inertiajs/react';

import { Field } from '@/components/field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { AuthLayout } from '@/layouts/auth-layout';
import { t } from '@/lib/i18n';

export default function Login() {
    return (
        <AuthLayout title={t('auth.login.title')} description={t('auth.login.description')}>
            <Head title={t('auth.login.title')} />
            <Form action="/login" method="post" resetOnError={['password']} className="grid gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field
                            name="email"
                            type="email"
                            label={t('auth.login.email')}
                            error={errors.email}
                            autoComplete="username"
                            autoFocus
                            required
                        />
                        <Field
                            name="password"
                            type="password"
                            label={t('auth.login.password')}
                            error={errors.password}
                            autoComplete="current-password"
                            required
                        />
                        <div className="flex items-center gap-2">
                            <Checkbox id="remember" name="remember" />
                            <Label htmlFor="remember" className="font-normal text-muted-foreground">
                                {t('auth.login.remember')}
                            </Label>
                        </div>
                        <Button type="submit" disabled={processing}>
                            {t('auth.login.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
