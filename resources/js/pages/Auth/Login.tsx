import { Button } from '@base-ui/react/button';
import { Head, Link, useForm } from '@inertiajs/react';
import { useEffect } from 'react';

export default function Login() {
    const form = useForm({ email: '', password: '' });

    useEffect(() => {
        const invalidField = form.errors.email ? 'email' : form.errors.password ? 'password' : undefined;
        if (invalidField) window.requestAnimationFrame(() => document.getElementById(invalidField)?.focus());
    }, [form.errors.email, form.errors.password]);

    function submit(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <>
            <Head title="Sign in" />
            <main className="page-container flex min-h-screen items-center py-8 sm:py-12">
                <section className="grid w-full overflow-hidden rounded-[2rem] border border-line bg-surface shadow-[0_24px_70px_-48px_rgba(37,38,34,0.42)] lg:min-h-[620px] lg:grid-cols-[1.05fr_0.95fr]">
                    <div className="flex flex-col justify-between bg-ink p-6 text-[#f4f3ef] sm:p-12 lg:p-16">
                        <Link className="flex w-fit items-center gap-3" href="/login" aria-label="ai-base-k sign in">
                            <span className="grid h-10 w-10 place-items-center rounded-xl border border-white/20 text-sm font-semibold tracking-tight">
                                ak
                            </span>
                            <span className="text-sm font-semibold tracking-[0.16em]">AI BASE K</span>
                        </Link>
                        <div className="max-w-lg py-16">
                            <p className="mb-5 text-xs font-semibold tracking-[0.22em] text-[#c8c9c1]">
                                A PRIVATE REFERENCE LIBRARY
                            </p>
                            <h1 className="break-words font-sans text-4xl leading-[1.02] tracking-[-0.045em] sm:text-6xl">
                                Keep good ideas close.
                            </h1>
                            <p className="mt-6 max-w-md text-base leading-7 text-[#c8c9c1]">
                                A home for screenshots, design references, guides, and patterns you want to find again.
                            </p>
                        </div>
                        <p className="text-xs tracking-wide text-[#b8b9b2]">Organize once. Search from any project.</p>
                    </div>

                    <div className="flex items-center justify-center p-6 sm:p-12 lg:p-16">
                        <div className="w-full max-w-sm">
                            <p className="text-sm font-medium text-muted">Welcome back</p>
                            <h2 className="mt-2 text-3xl font-semibold tracking-[-0.04em]">Sign in to your library</h2>
                            <p className="mt-3 text-sm leading-6 text-muted">
                                Use the administrator account created during setup.
                            </p>

                            <form className="mt-9 space-y-5" onSubmit={submit}>
                                <div>
                                    <label className="mb-2 block text-sm font-medium" htmlFor="email">
                                        Email address
                                    </label>
                                    <input
                                        autoComplete="username"
                                        aria-describedby={form.errors.email ? 'email-error' : undefined}
                                        aria-invalid={Boolean(form.errors.email)}
                                        className="w-full rounded-xl border border-control-line bg-white px-4 py-3 text-sm transition placeholder:text-[#9a9b94] hover:border-[#777970] focus:border-ink focus:outline-none"
                                        id="email"
                                        name="email"
                                        onChange={(event) => form.setData('email', event.target.value)}
                                        placeholder="you@example.com"
                                        type="email"
                                        value={form.data.email}
                                    />
                                    {form.errors.email && (
                                        <p
                                            className="mt-2 text-sm font-medium text-danger"
                                            id="email-error"
                                            role="alert"
                                        >
                                            {form.errors.email}
                                        </p>
                                    )}
                                </div>

                                <div>
                                    <div className="mb-2 flex items-center justify-between">
                                        <label className="block text-sm font-medium" htmlFor="password">
                                            Password
                                        </label>
                                        <span className="text-xs text-muted">Private workspace</span>
                                    </div>
                                    <input
                                        autoComplete="current-password"
                                        aria-describedby={form.errors.password ? 'password-error' : undefined}
                                        aria-invalid={Boolean(form.errors.password)}
                                        className="w-full rounded-xl border border-control-line bg-white px-4 py-3 text-sm transition placeholder:text-[#9a9b94] hover:border-[#777970] focus:border-ink focus:outline-none"
                                        id="password"
                                        name="password"
                                        onChange={(event) => form.setData('password', event.target.value)}
                                        type="password"
                                        value={form.data.password}
                                    />
                                    {form.errors.password && (
                                        <p
                                            className="mt-2 text-sm font-medium text-danger"
                                            id="password-error"
                                            role="alert"
                                        >
                                            {form.errors.password}
                                        </p>
                                    )}
                                </div>

                                <Button
                                    className="inline-flex w-full items-center justify-center rounded-xl bg-accent px-4 py-3 text-sm font-medium text-white transition hover:bg-[#4b4d45] disabled:cursor-wait disabled:opacity-70"
                                    disabled={form.processing}
                                    focusableWhenDisabled
                                    type="submit"
                                >
                                    {form.processing ? 'Signing in…' : 'Sign in'}
                                </Button>
                            </form>

                            <p className="mt-7 border-t border-line pt-5 text-xs leading-5 text-muted">
                                Need an administrator account? Run{' '}
                                <code className="rounded bg-paper px-1.5 py-0.5 font-sans">laravel admin:create</code>{' '}
                                on the app host.
                            </p>
                        </div>
                    </div>
                </section>
            </main>
        </>
    );
}
