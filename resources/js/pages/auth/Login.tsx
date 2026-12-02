import { Form, Link } from '@inertiajs/react';

import { Field, buttonClass, inputClass } from '@/components/Field';
import GuestLayout from '@/layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="Log in">
            <Form action="/login" method="post" resetOnError={['password']} className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" error={errors.email}>
                            <input name="email" type="email" autoComplete="email" autoFocus className={inputClass} />
                        </Field>
                        <Field label="Password" error={errors.password}>
                            <input
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                className={inputClass}
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-sm text-slate-600">
                            <input name="remember" type="checkbox" value="true" /> Remember me
                        </label>
                        <button type="submit" disabled={processing} className={`${buttonClass} w-full`}>
                            Log in
                        </button>
                        <p className="text-center text-sm text-slate-600">
                            No account?{' '}
                            <Link href="/register" className="text-indigo-600 hover:underline">
                                Register
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
