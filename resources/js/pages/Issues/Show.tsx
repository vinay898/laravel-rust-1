import { Link, router } from '@inertiajs/react';

import StatusBadge from '@/components/StatusBadge';
import AppLayout from '@/layouts/AppLayout';
import type { Issue } from '@/types';

interface Props {
    issue: Issue;
    can: { update: boolean; delete: boolean };
}

export default function Show({ issue, can }: Props) {
    function destroy() {
        if (window.confirm('Delete this issue?')) {
            router.delete(`/issues/${issue.id}`);
        }
    }

    return (
        <AppLayout title={issue.title}>
            <Link href="/issues" className="text-sm text-slate-500 hover:text-slate-900">
                ← All issues
            </Link>
            <div className="mt-4 rounded-lg border border-slate-200 bg-white p-6">
                <div className="flex items-start justify-between gap-4">
                    <h1 className="text-2xl font-semibold">
                        <span className="text-slate-400">#{issue.id}</span> {issue.title}
                    </h1>
                    <StatusBadge status={issue.status} />
                </div>
                <dl className="mt-4 grid grid-cols-2 gap-4 text-sm sm:grid-cols-3">
                    <div>
                        <dt className="text-slate-500">Reporter</dt>
                        <dd>{issue.reporter?.name}</dd>
                    </div>
                    <div>
                        <dt className="text-slate-500">Assignee</dt>
                        <dd>{issue.assignee?.name ?? 'Unassigned'}</dd>
                    </div>
                    <div>
                        <dt className="text-slate-500">Opened</dt>
                        <dd>{new Date(issue.created_at).toLocaleString()}</dd>
                    </div>
                </dl>
                <p className="mt-6 whitespace-pre-wrap text-slate-800">{issue.description}</p>
                {(can.update || can.delete) && (
                    <div className="mt-6 flex gap-3 border-t border-slate-100 pt-4">
                        {can.update && (
                            <Link
                                href={`/issues/${issue.id}/edit`}
                                className="rounded-md border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50"
                            >
                                Edit
                            </Link>
                        )}
                        {can.delete && (
                            <button
                                onClick={destroy}
                                className="rounded-md px-4 py-2 text-sm text-red-600 hover:bg-red-50"
                            >
                                Delete
                            </button>
                        )}
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
