import { Form } from '@inertiajs/react';

import { Field, buttonClass, inputClass } from '@/components/Field';
import { type Assignee, type Issue, statusLabels } from '@/types';

interface Props {
    action: string;
    method: 'post' | 'put';
    assignees: Assignee[];
    issue?: Issue;
    submitLabel: string;
}

export default function IssueForm({ action, method, assignees, issue, submitLabel }: Props) {
    return (
        <Form action={action} method={method} className="space-y-4 rounded-lg border border-slate-200 bg-white p-6">
            {({ errors, processing }) => (
                <>
                    <Field label="Title" error={errors.title}>
                        <input name="title" defaultValue={issue?.title} className={inputClass} />
                    </Field>
                    <Field label="Description" error={errors.description}>
                        <textarea
                            name="description"
                            rows={6}
                            defaultValue={issue?.description}
                            className={inputClass}
                        />
                    </Field>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label="Status" error={errors.status}>
                            <select name="status" defaultValue={issue?.status ?? 'open'} className={inputClass}>
                                {Object.entries(statusLabels).map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label="Assignee" error={errors.assignee_id}>
                            <select name="assignee_id" defaultValue={issue?.assignee_id ?? ''} className={inputClass}>
                                <option value="">Unassigned</option>
                                {assignees.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name}
                                    </option>
                                ))}
                            </select>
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
