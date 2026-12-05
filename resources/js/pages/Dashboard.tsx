import { Head, usePage } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

interface Props {
    users: number;
    memberSince: string;
}

export default function Dashboard({ users, memberSince }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <AppLayout>
            <Head title="Dashboard" />

            <div className="flex flex-col gap-8">
                <div>
                    <h1 className="text-2xl font-semibold text-zinc-900">Hello, {auth.user?.name}</h1>
                    <p className="mt-1 text-sm text-zinc-500">Here's what's happening today.</p>
                </div>

                <div className="grid gap-4 sm:grid-cols-3">
                    <Stat label="Total users" value={users.toLocaleString()} />
                    <Stat label="Member since" value={new Date(memberSince).toLocaleDateString()} />
                    <Stat label="Email" value={auth.user?.email_verified_at ? 'Verified' : 'Unverified'} />
                </div>

                <div className="rounded-xl border border-zinc-200 bg-white p-6">
                    <h2 className="font-medium text-zinc-900">Getting started</h2>
                    <p className="mt-2 text-sm text-zinc-500">
                        Add pages in <code className="text-zinc-700">resources/js/pages</code> and routes in{' '}
                        <code className="text-zinc-700">src/routes/web.rs</code>.
                    </p>
                </div>
            </div>
        </AppLayout>
    );
}

function Stat({ label, value }: { label: string; value: string }) {
    return (
        <div className="rounded-xl border border-zinc-200 bg-white p-5">
            <div className="text-sm text-zinc-500">{label}</div>
            <div className="mt-1 text-2xl font-semibold text-zinc-900">{value}</div>
        </div>
    );
}
