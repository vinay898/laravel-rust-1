import UserForm from '@/components/UserForm';
import AppLayout from '@/layouts/AppLayout';
import type { User } from '@/types';

export default function Edit({ user }: { user: User }) {
    return (
        <AppLayout title={`Edit ${user.name}`}>
            <h1 className="mb-6 text-2xl font-semibold">Edit {user.name}</h1>
            <UserForm action={`/users/${user.id}`} method="put" user={user} submitLabel="Save changes" />
        </AppLayout>
    );
}
