import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '@/types';

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { auth, name } = page.props;
    const { toast } = page.flash;

    return (
        <div className="min-h-screen bg-slate-50 text-slate-900">
            <Head title={title} />
            <header className="border-b border-slate-200 bg-white">
                <div className="mx-auto flex max-w-5xl items-center gap-6 px-4 py-3">
                    <Link href="/issues" className="font-semibold">
                        {name} Tracker
                    </Link>
                    <nav className="flex gap-4 text-sm text-slate-600">
                        <Link href="/issues" className="hover:text-slate-900">
                            Issues
                        </Link>
                        {auth.can.manageUsers && (
                            <Link href="/users" className="hover:text-slate-900">
                                Users
                            </Link>
                        )}
                    </nav>
                    {auth.user && (
                        <div className="ml-auto flex items-center gap-3 text-sm">
                            <span className="text-slate-600">
                                {auth.user.name}
                                {auth.user.role === 'admin' && (
                                    <span className="ml-2 rounded bg-indigo-100 px-1.5 py-0.5 text-xs text-indigo-700">
                                        admin
                                    </span>
                                )}
                            </span>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="text-slate-600 hover:text-slate-900"
                            >
                                Log out
                            </Link>
                        </div>
                    )}
                </div>
            </header>
            <main className="mx-auto max-w-5xl px-4 py-8">
                {typeof toast === 'string' && (
                    <div role="status" className="mb-6 rounded-md bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                        {toast}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
