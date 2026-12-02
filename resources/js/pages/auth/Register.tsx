import { Form, Link } from '@inertiajs/react';

import { Field, buttonClass, inputClass } from '@/components/Field';
import GuestLayout from '@/layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="Create an account">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" error={errors.name}>
                            <input name="name" autoComplete="name" autoFocus className={inputClass} />
                        </Field>
                        <Field label="Email" error={errors.email}>
                            <input name="email" type="email" autoComplete="email" className={inputClass} />
                        </Field>
                        <Field label="Password" error={errors.password}>
                            <input name="password" type="password" autoComplete="new-password" className={inputClass} />
                        </Field>
                        <Field label="Confirm password" error={errors.password_confirmation}>
                            <input
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                className={inputClass}
                            />
                        </Field>
                        <button type="submit" disabled={processing} className={`${buttonClass} w-full`}>
                            Register
                        </button>
                        <p className="text-center text-sm text-slate-600">
                            Already registered?{' '}
                            <Link href="/login" className="text-indigo-600 hover:underline">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
