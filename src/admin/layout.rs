use maud::{DOCTYPE, Markup, PreEscaped, html};

use crate::admin::auth::AdminUser;

pub struct PageNotice<'a> {
    pub tone: NoticeTone,
    pub message: &'a str,
}

#[derive(Clone, Copy)]
pub enum NoticeTone {
    Info,
    Warn,
    Error,
}

pub fn layout(
    title: &str,
    active: &str,
    current_user: &AdminUser,
    notice: Option<PageNotice<'_>>,
    content: Markup,
) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "SoundSonic Admin - " (title) }
                script src="https://cdn.tailwindcss.com" {}
                script {
                    (PreEscaped(r##"
                    tailwind.config = {
                        darkMode: 'class',
                        theme: {
                            extend: {
                                colors: {
                                    primary: {"50":"#eff6ff","100":"#dbeafe","200":"#bfdbfe","300":"#93c5fd","400":"#60a5fa","500":"#3b82f6","600":"#2563eb","700":"#1d4ed8","800":"#1e40af","900":"#1e3a8a","950":"#172554"}
                                },
                                fontFamily: {
                                    sans: ['Inter', 'sans-serif'],
                                }
                            }
                        }
                    }
                    "##))
                }
                link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&display=swap" rel="stylesheet";
                script src="https://unpkg.com/@phosphor-icons/web" {}
                style {
                    (PreEscaped(r##"
                        body { font-family: 'Inter', sans-serif; background-color: #0f172a; color: #f8fafc; }
                        .glass {
                            background: rgba(30, 41, 59, 0.72);
                            backdrop-filter: blur(12px);
                            -webkit-backdrop-filter: blur(12px);
                            border: 1px solid rgba(255, 255, 255, 0.05);
                        }
                        .glass-card {
                            background: rgba(30, 41, 59, 0.42);
                            backdrop-filter: blur(16px);
                            border: 1px solid rgba(255, 255, 255, 0.08);
                            box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.2), 0 2px 4px -1px rgba(0, 0, 0, 0.1);
                        }
                        .nav-link { transition: all 0.2s ease-in-out; border-left: 3px solid transparent; }
                        .nav-link:hover { background-color: rgba(51, 65, 85, 0.5); color: #fff; border-left-color: #3b82f6; }
                        .nav-link.active { background-color: rgba(51, 65, 85, 0.85); color: #fff; border-left-color: #3b82f6; font-weight: 500; }
                        ::-webkit-scrollbar { width: 8px; height: 8px; }
                        ::-webkit-scrollbar-track { background: #0f172a; }
                        ::-webkit-scrollbar-thumb { background: #334155; border-radius: 4px; }
                        ::-webkit-scrollbar-thumb:hover { background: #475569; }
                    "##))
                }
            }
            body class="min-h-screen flex overflow-hidden antialiased selection:bg-primary-500 selection:text-white" {
                aside class="w-64 glass flex flex-col z-20 flex-shrink-0" {
                    div class="h-16 flex items-center px-6 font-bold text-xl tracking-tight border-b border-white/10 gap-2 text-white" {
                        i class="ph-fill ph-waves text-primary-500 text-2xl" {}
                        "SoundSonic"
                    }
                    nav class="flex-1 overflow-y-auto py-4 space-y-1" {
                        (nav_link(active, "dashboard", "/admin", "ph-squares-four", "Dashboard"))

                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Manage" }
                        (nav_link(active, "users", "/admin/users", "ph-users", "Users & Roles"))
                        (nav_link(active, "library", "/admin/library", "ph-books", "Library"))
                        (nav_link(active, "clients", "/admin/clients", "ph-devices", "Clients"))

                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Server" }
                        (nav_link(active, "playback", "/admin/playback", "ph-play-circle", "Playback"))
                        (nav_link(active, "settings", "/admin/settings", "ph-gear", "Settings"))
                        (nav_link(active, "jobs", "/admin/jobs", "ph-arrows-clockwise", "Jobs"))

                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Diagnostics" }
                        (nav_link(active, "logs", "/admin/logs", "ph-terminal-window", "Logs"))
                        (nav_link(active, "about", "/admin/about", "ph-info", "About"))
                    }
                    div class="p-4 border-t border-white/10" {
                        div class="flex items-center gap-3 px-2" {
                            div class=(if current_user.is_bootstrap {
                                "w-8 h-8 rounded-full bg-gradient-to-tr from-amber-500 to-amber-700 flex items-center justify-center text-sm font-bold shadow-lg shadow-amber-500/20"
                            } else {
                                "w-8 h-8 rounded-full bg-gradient-to-tr from-primary-500 to-primary-700 flex items-center justify-center text-sm font-bold shadow-lg shadow-primary-500/20"
                            }) {
                                (current_user.username.chars().next().unwrap_or('A').to_ascii_uppercase())
                            }
                            div class="flex-1 min-w-0" {
                                p class="text-sm font-medium text-white truncate" {
                                    @if current_user.is_bootstrap {
                                        "Bootstrap Session"
                                    } @else {
                                        (&current_user.username)
                                    }
                                }
                                p class="text-xs text-slate-400 truncate" { (&current_user.email) }
                            }
                        }
                    }
                }

                main class="flex-1 flex flex-col min-w-0 overflow-hidden relative" {
                    div class="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] rounded-full bg-primary-900/20 blur-[120px] pointer-events-none" {}
                    div class="absolute bottom-[-10%] right-[-10%] w-[40%] h-[40%] rounded-full bg-blue-900/10 blur-[120px] pointer-events-none" {}

                    header class="h-16 glass flex items-center justify-between px-8 z-10" {
                        h1 class="text-xl font-semibold text-white tracking-tight" { (title) }
                        div class="flex items-center gap-3 text-slate-400" {
                            @if current_user.is_bootstrap {
                                span class="inline-flex items-center gap-2 rounded-full border border-amber-500/30 bg-amber-500/10 px-3 py-1 text-xs font-semibold text-amber-300" {
                                    i class="ph ph-warning-circle" {}
                                    "Bootstrap mode"
                                }
                            }
                            form action="/admin/logout" method="GET" {
                                button type="submit" class="text-sm border border-slate-700 hover:bg-slate-800 px-3 py-1.5 rounded-md transition-colors flex items-center gap-2 text-slate-300 hover:text-white" {
                                    i class="ph ph-sign-out" {} "Logout"
                                }
                            }
                        }
                    }
                    div class="flex-1 overflow-y-auto p-8 z-10" {
                        div class="max-w-7xl mx-auto space-y-6" {
                            @if let Some(notice) = notice {
                                (notice_banner(notice))
                            }
                            (content)
                        }
                    }
                }
            }
        }
    }
}

fn nav_link(active: &str, nav_id: &str, href: &str, icon: &str, label: &str) -> Markup {
    let classes = if active == nav_id {
        "nav-link active flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300"
    } else {
        "nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300"
    };

    html! {
        a href=(href) class=(classes) {
            i class=(format!("ph {icon} text-lg")) {}
            (label)
        }
    }
}

fn notice_banner(notice: PageNotice<'_>) -> Markup {
    let (classes, icon) = match notice.tone {
        NoticeTone::Info => (
            "border border-sky-500/20 bg-sky-500/10 text-sky-100",
            "ph-info",
        ),
        NoticeTone::Warn => (
            "border border-amber-500/20 bg-amber-500/10 text-amber-100",
            "ph-warning-circle",
        ),
        NoticeTone::Error => (
            "border border-rose-500/20 bg-rose-500/10 text-rose-100",
            "ph-warning-octagon",
        ),
    };

    html! {
        div class=(format!("glass-card rounded-xl p-4 flex items-start gap-3 {classes}")) {
            i class=(format!("ph {icon} text-lg mt-0.5")) {}
            p class="text-sm leading-6" { (notice.message) }
        }
    }
}
