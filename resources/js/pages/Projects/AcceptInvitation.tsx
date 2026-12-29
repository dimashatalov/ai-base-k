import { Head, Link, router } from '@inertiajs/react';
import { AdminShell } from '../../components/AdminShell';

interface Props {
    user: string;
    project_name: string;
    email: string;
    token: string;
}

export default function AcceptInvitation({ email, project_name, token, user }: Props) {
    return (
        <>
            <Head title={`Join ${project_name}`} />
            <AdminShell current="projects" user={user}>
                <main className="py-10">
                    <div className="page-container max-w-xl">
                        <section className="rounded-2xl border border-line bg-surface p-6 sm:p-8">
                            <p className="text-xs font-semibold tracking-[0.18em] text-muted">PROJECT INVITATION</p>
                            <h1 className="mt-2 break-words font-sans text-4xl tracking-[-0.045em]">
                                Join {project_name}
                            </h1>
                            <p className="mt-4 text-sm leading-6 text-muted">
                                This invitation is for <strong className="break-all text-ink">{email}</strong>. You are
                                signed in as {user}.
                            </p>
                            <div className="mt-6 flex flex-col-reverse gap-3 sm:flex-row">
                                <Link
                                    className="inline-flex min-h-11 items-center justify-center rounded-lg border border-line px-4 text-sm font-semibold hover:bg-neutral-soft focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    href="/admin/projects"
                                >
                                    Cancel
                                </Link>
                                <button
                                    className="min-h-11 rounded-lg bg-ink px-4 text-sm font-semibold text-white hover:bg-[#3b3c37] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ink"
                                    onClick={() => router.post(`/project-invitations/${token}`)}
                                    type="button"
                                >
                                    Accept invitation
                                </button>
                            </div>
                        </section>
                    </div>
                </main>
            </AdminShell>
        </>
    );
}
