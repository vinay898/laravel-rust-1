import { Form } from '@inertiajs/react';

import { Field, buttonClass, inputClass } from '@/components/Field';
import type { User } from '@/types';

interface Props {
    action: string;
    method: 'post' | 'put';
    user?: User;
    submitLabel: string;
}

export default function UserForm({ action, method, user, submitLabel }: Props) {
    return (
        <Form action={action} method={method} className="space-y-4 rounded-lg border border-slate-200 bg-white p-6">
            {({ errors, processing }) => (
                <>
                    <Field label="Name" error={errors.name}>
                        <input name="name" defaultValue={user?.name} className={inputClass} />
                    </Field>
                    <Field label="Email" error={errors.email}>
                        <input name="email" type="email" defaultValue={user?.email} className={inputClass} />
                    </Field>
                    <Field label="Role" error={errors.role}>
                        <select name="role" defaultValue={user?.role ?? 'member'} className={inputClass}>
                            <option value="member">Member</option>
                            <option value="admin">Admin</option>
                        </select>
                    </Field>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={user ? 'New password (optional)' : 'Password'} error={errors.password}>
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
                    </div>
                    <button type="submit" disabled={processing} className={buttonClass}>
                        {submitLabel}
                    </button>
                </>
            )}
        </Form>
    );
}
