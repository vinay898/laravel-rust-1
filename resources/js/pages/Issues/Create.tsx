import IssueForm from '@/components/IssueForm';
import AppLayout from '@/layouts/AppLayout';
import type { Assignee } from '@/types';

export default function Create({ assignees }: { assignees: Assignee[] }) {
    return (
        <AppLayout title="New issue">
            <h1 className="mb-6 text-2xl font-semibold">New issue</h1>
            <IssueForm action="/issues" method="post" assignees={assignees} submitLabel="Create issue" />
        </AppLayout>
    );
}
