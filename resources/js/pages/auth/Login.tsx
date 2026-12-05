import { Form, Head } from '@inertiajs/react';

export default function Login() {
    return (
        <>
            <Head title="Log in" />

            <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-4">
                <div className="w-full max-w-sm">
                    <div className="mb-8 text-center">
                        <h1 className="text-2xl font-semibold text-zinc-900">Welcome back</h1>
                        <p className="mt-1 text-sm text-zinc-500">Log in to your account</p>
                    </div>

                    <Form
                        action="/login"
                        method="post"
                        resetOnError={['password']}
                        className="flex flex-col gap-5 rounded-xl border border-zinc-200 bg-white p-6 shadow-sm"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field label="Email" error={errors.email}>
                                    <input
                                        type="email"
                                        name="email"
                                        required
                                        autoFocus
                                        autoComplete="email"
                                        placeholder="you@example.com"
                                        className={inputClass}
                                    />
                                </Field>

                                <Field label="Password" error={errors.password}>
                                    <input
                                        type="password"
                                        name="password"
                                        required
                                        autoComplete="current-password"
                                        className={inputClass}
                                    />
                                </Field>

                                <label className="flex items-center gap-2 text-sm text-zinc-600">
                                    <input
                                        type="checkbox"
                                        name="remember"
                                        value="1"
                                        className="size-4 rounded border-zinc-300"
                                    />
                                    Remember me
                                </label>

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-lg bg-zinc-900 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-zinc-700 disabled:opacity-50"
                                >
                                    {processing ? 'Logging in…' : 'Log in'}
                                </button>
                            </>
                        )}
                    </Form>
                </div>
            </div>
        </>
    );
}

const inputClass =
    'w-full rounded-lg border border-zinc-300 px-3 py-2 text-sm text-zinc-900 outline-none transition focus:border-zinc-900 focus:ring-2 focus:ring-zinc-900/10';

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium text-zinc-700">{label}</span>
            {children}
            {error && <span className="text-sm text-red-600">{error}</span>}
        </label>
    );
}
