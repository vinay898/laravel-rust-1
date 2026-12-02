import { Link, router } from '@inertiajs/react';

import { inputClass } from '@/components/Field';
import Pagination from '@/components/Pagination';
import StatusBadge from '@/components/StatusBadge';
import AppLayout from '@/layouts/AppLayout';
import { type Assignee, type Issue, type Paginator, type Status, statusLabels } from '@/types';

interface Props {
    issues: Paginator<Issue>;
    filters: { status: Status | null; assignee: number | null; q: string };
    assignees: Assignee[];
}

export default function Index({ issues, filters, assignees }: Props) {
    function applyFilter(changes: Partial<Props['filters']>) {
        const next = { ...filters, ...changes };
        const query = Object.fromEntries(Object.entries(next).filter(([, value]) => value !== null && value !== ''));
        router.get('/issues', query, { preserveState: true, replace: true });
    }

    return (
        <AppLayout title="Issues">
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Issues</h1>
                <Link
                    href="/issues/create"
                    className="rounded-md bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500"
                >
                    New issue
                </Link>
            </div>

            <div className="mb-4 grid gap-3 sm:grid-cols-3">
                <input
                    placeholder="Search titles…"
                    defaultValue={filters.q}
                    onKeyDown={(event) => event.key === 'Enter' && applyFilter({ q: event.currentTarget.value })}
                    className={inputClass}
                />
                <select
                    value={filters.status ?? ''}
                    onChange={(event) => applyFilter({ status: (event.target.value || null) as Status | null })}
                    className={inputClass}
                >
                    <option value="">All statuses</option>
                    {Object.entries(statusLabels).map(([value, label]) => (
                        <option key={value} value={value}>
                            {label}
                        </option>
                    ))}
                </select>
                <select
                    value={filters.assignee ?? ''}
                    onChange={(event) =>
                        applyFilter({ assignee: event.target.value ? Number(event.target.value) : null })
                    }
                    className={inputClass}
                >
                    <option value="">Any assignee</option>
                    {assignees.map((user) => (
                        <option key={user.id} value={user.id}>
                            {user.name}
                        </option>
                    ))}
                </select>
            </div>

            <div className="overflow-hidden rounded-lg border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="bg-slate-50 text-slate-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">#</th>
                            <th className="px-4 py-2 font-medium">Title</th>
                            <th className="px-4 py-2 font-medium">Status</th>
                            <th className="px-4 py-2 font-medium">Assignee</th>
                            <th className="px-4 py-2 font-medium">Reporter</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {issues.data.map((issue) => (
                            <tr key={issue.id} className="hover:bg-slate-50">
                                <td className="px-4 py-2 text-slate-500">{issue.id}</td>
                                <td className="px-4 py-2">
                                    <Link
                                        href={`/issues/${issue.id}`}
                                        className="font-medium text-indigo-700 hover:underline"
                                    >
                                        {issue.title}
                                    </Link>
                                </td>
                                <td className="px-4 py-2">
                                    <StatusBadge status={issue.status} />
                                </td>
                                <td className="px-4 py-2">
                                    {issue.assignee?.name ?? <span className="text-slate-400">Unassigned</span>}
                                </td>
                                <td className="px-4 py-2">{issue.reporter?.name}</td>
                            </tr>
                        ))}
                        {issues.data.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-8 text-center text-slate-500">
                                    No issues match these filters.
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
            <Pagination links={issues.links} />
        </AppLayout>
    );
}
