import UserForm from '@/components/UserForm';
import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="New user">
            <h1 className="mb-6 text-2xl font-semibold">New user</h1>
            <UserForm action="/users" method="post" submitLabel="Create user" />
        </AppLayout>
    );
}
