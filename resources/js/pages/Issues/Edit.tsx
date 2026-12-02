import IssueForm from '@/components/IssueForm';
import AppLayout from '@/layouts/AppLayout';
import type { Assignee, Issue } from '@/types';

export default function Edit({ issue, assignees }: { issue: Issue; assignees: Assignee[] }) {
    return (
        <AppLayout title={`Edit issue #${issue.id}`}>
            <h1 className="mb-6 text-2xl font-semibold">Edit issue #{issue.id}</h1>
            <IssueForm
                action={`/issues/${issue.id}`}
                method="put"
                issue={issue}
                assignees={assignees}
                submitLabel="Save changes"
            />
        </AppLayout>
    );
}
