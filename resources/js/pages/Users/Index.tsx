import { Link, router, usePage } from '@inertiajs/react';

import Pagination from '@/components/Pagination';
import AppLayout from '@/layouts/AppLayout';
import type { Paginator, SharedProps, User } from '@/types';

export default function Index({ users }: { users: Paginator<User> }) {
    const { auth } = usePage<SharedProps>().props;

    function destroy(user: User) {
        if (window.confirm(`Delete ${user.name}? Issues they reported are deleted too.`)) {
            router.delete(`/users/${user.id}`);
        }
    }

    return (
        <AppLayout title="Users">
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-2xl font-semibold">Users</h1>
                <Link
                    href="/users/create"
                    className="rounded-md bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-500"
                >
                    New user
                </Link>
            </div>
            <div className="overflow-hidden rounded-lg border border-slate-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="bg-slate-50 text-slate-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">Name</th>
                            <th className="px-4 py-2 font-medium">Email</th>
                            <th className="px-4 py-2 font-medium">Role</th>
                            <th className="px-4 py-2 font-medium">Reported</th>
                            <th className="px-4 py-2 font-medium">Assigned</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                        {users.data.map((user) => (
                            <tr key={user.id}>
                                <td className="px-4 py-2 font-medium">{user.name}</td>
                                <td className="px-4 py-2 text-slate-600">{user.email}</td>
                                <td className="px-4 py-2 capitalize">{user.role}</td>
                                <td className="px-4 py-2">{user.reported_issues_count}</td>
                                <td className="px-4 py-2">{user.assigned_issues_count}</td>
                                <td className="px-4 py-2 text-right">
                                    <Link href={`/users/${user.id}/edit`} className="text-indigo-600 hover:underline">
                                        Edit
                                    </Link>
                                    {user.id !== auth.user?.id && (
                                        <button
                                            onClick={() => destroy(user)}
                                            className="ml-3 text-red-600 hover:underline"
                                        >
                                            Delete
                                        </button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <Pagination links={users.links} />
        </AppLayout>
    );
}
