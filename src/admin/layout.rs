use maud::{html, Markup, DOCTYPE};

pub fn layout(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "SoundSonic Admin - " (title) }
                script src="https://cdn.tailwindcss.com" {}
                // Tailwind Config for custom colors/fonts if needed
                script {
                    (maud::PreEscaped(r##"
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
                // Add Phosphor icons for beautiful lightweight UI icons
                script src="https://unpkg.com/@phosphor-icons/web" {}
                
                style {
                    (maud::PreEscaped(r##"
                        body { font-family: 'Inter', sans-serif; background-color: #0f172a; color: #f8fafc; }
                        /* Glassmorphism utilities */
                        .glass {
                            background: rgba(30, 41, 59, 0.7);
                            backdrop-filter: blur(12px);
                            -webkit-backdrop-filter: blur(12px);
                            border: 1px solid rgba(255, 255, 255, 0.05);
                        }
                        .glass-card {
                            background: rgba(30, 41, 59, 0.4);
                            backdrop-filter: blur(16px);
                            border: 1px solid rgba(255, 255, 255, 0.08);
                            box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.2), 0 2px 4px -1px rgba(0, 0, 0, 0.1);
                        }
                        .nav-link { transition: all 0.2s ease-in-out; border-left: 3px solid transparent; }
                        .nav-link:hover { background-color: rgba(51, 65, 85, 0.5); color: #fff; border-left-color: #3b82f6; }
                        .nav-link.active { background-color: rgba(51, 65, 85, 0.8); color: #fff; border-left-color: #3b82f6; font-weight: 500; }
                        
                        /* Custom scrollbar for dark mode */
                        ::-webkit-scrollbar { width: 8px; height: 8px; }
                        ::-webkit-scrollbar-track { background: #0f172a; }
                        ::-webkit-scrollbar-thumb { background: #334155; border-radius: 4px; }
                        ::-webkit-scrollbar-thumb:hover { background: #475569; }
                    "##))
                }
            }
            body class="h-screen flex overflow-hidden antialiased selection:bg-primary-500 selection:text-white" {
                // Sidebar
                aside class="w-64 glass flex flex-col z-20 flex-shrink-0" {
                    div class="h-16 flex items-center px-6 font-bold text-xl tracking-tight border-b border-white/10 gap-2 text-white" {
                        i class="ph-fill ph-waves text-primary-500 text-2xl" {}
                        "SoundSonic"
                    }
                    nav class="flex-1 overflow-y-auto py-4 space-y-1" {
                        // Using simplistic path matching logic conceptually handled in UI. We'll just define the links.
                        a href="/admin" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-squares-four text-lg" {} "Dashboard" 
                        }
                        
                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Manage" }
                        a href="/admin/users" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-users text-lg" {} "Users & Roles" 
                        }
                        a href="/admin/library" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-books text-lg" {} "Library" 
                        }
                        a href="/admin/clients" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-devices text-lg" {} "API Clients" 
                        }
                        
                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Server" }
                        a href="/admin/playback" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-play-circle text-lg" {} "Playback/Stream" 
                        }
                        a href="/admin/settings" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-gear text-lg" {} "Settings" 
                        }
                        a href="/admin/jobs" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-arrows-clockwise text-lg" {} "Background Jobs" 
                        }
                        
                        div class="px-6 pt-4 pb-2 text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Diagnostics" }
                        a href="/admin/logs" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-terminal-window text-lg" {} "Logs & Debug" 
                        }
                        a href="/admin/about" class="nav-link flex items-center gap-3 px-6 py-2.5 text-sm font-medium text-slate-300" { 
                            i class="ph ph-info text-lg" {} "About" 
                        }
                    }
                    div class="p-4 border-t border-white/10" {
                        div class="flex items-center gap-3 px-2" {
                            div class="w-8 h-8 rounded-full bg-gradient-to-tr from-primary-500 to-primary-700 flex items-center justify-center text-sm font-bold shadow-lg shadow-primary-500/20" {
                                "A"
                            }
                            div class="flex-1 min-w-0" {
                                p class="text-sm font-medium text-white truncate" { "Administrator" }
                                p class="text-xs text-slate-400 truncate" { "admin@local" }
                            }
                        }
                    }
                }
                
                // Main Content
                main class="flex-1 flex flex-col min-w-0 overflow-hidden relative" {
                    // Decorative background glow
                    div class="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] rounded-full bg-primary-900/20 blur-[120px] pointer-events-none" {}
                    div class="absolute bottom-[-10%] right-[-10%] w-[40%] h-[40%] rounded-full bg-blue-900/10 blur-[120px] pointer-events-none" {}
                    
                    header class="h-16 glass flex items-center justify-between px-8 z-10" {
                        h1 class="text-xl font-semibold text-white tracking-tight flex items-center gap-2" { 
                            (title) 
                        }
                        div class="flex items-center gap-4 text-slate-400" {
                            button class="hover:text-white transition-colors" title="Notifications" { i class="ph ph-bell text-xl" {} }
                            button class="hover:text-white transition-colors" title="Server Status" { 
                                div class="relative" {
                                    i class="ph ph-hard-drives text-xl" {}
                                    span class="absolute top-0 right-0 w-2 h-2 bg-emerald-500 rounded-full border border-slate-900" {}
                                }
                            }
                            a href="/rest/ping.view" class="text-sm border border-slate-700 hover:bg-slate-800 px-3 py-1.5 rounded-md transition-colors flex items-center gap-2" {
                                i class="ph ph-sign-out" {} "Exit Panel"
                            }
                        }
                    }
                    div class="flex-1 overflow-y-auto p-8 z-10" {
                        div class="max-w-7xl mx-auto space-y-6" {
                            (content)
                        }
                    }
                }
            }
        }
    }
}
