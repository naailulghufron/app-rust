import { Link, usePage } from '@inertiajs/react';

import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: React.ReactNode }) {
    const { name, auth } = usePage<SharedProps>().props;
    const user = auth.user;

    return (
        <div className="min-h-screen bg-zinc-50">
            <header className="border-b border-zinc-200 bg-white">
                <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-4">
                    <div className="flex items-center gap-8">
                        <Link href="/dashboard" className="font-semibold text-zinc-900">
                            {name}
                        </Link>
                        <nav className="hidden gap-6 text-sm sm:flex">
                            <Link href="/dashboard" className="font-medium text-zinc-900">
                                Dashboard
                            </Link>
                        </nav>
                    </div>

                    {user && (
                        <div className="flex items-center gap-4">
                            <div className="hidden text-right sm:block">
                                <div className="text-sm font-medium text-zinc-900">{user.name}</div>
                                <div className="text-xs text-zinc-500">{user.email}</div>
                            </div>
                            <div className="flex size-9 items-center justify-center rounded-full bg-zinc-900 text-sm font-medium text-white">
                                {user.name.charAt(0).toUpperCase()}
                            </div>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="rounded-lg border border-zinc-300 px-3 py-1.5 text-sm text-zinc-700 transition hover:bg-zinc-100"
                            >
                                Log out
                            </Link>
                        </div>
                    )}
                </div>
            </header>

            <main className="mx-auto max-w-6xl px-4 py-8">{children}</main>
        </div>
    );
}
