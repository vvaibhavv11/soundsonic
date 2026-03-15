use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn index() -> Markup {
    layout("Dashboard Overview", html! {
        // Top Stats Row
        div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6" {
            div class="glass-card rounded-xl p-6 relative overflow-hidden group hover:-translate-y-1 transition-transform" {
                div class="absolute top-0 right-0 p-4 opacity-20 group-hover:opacity-40 transition-opacity" {
                    i class="ph-fill ph-music-notes text-6xl text-primary-500" {}
                }
                h3 class="text-slate-400 text-sm font-medium uppercase tracking-wider mb-2" { "Total Songs" }
                p class="text-4xl font-bold text-white mb-1" { "42,891" }
                p class="text-xs text-emerald-400 flex items-center gap-1" {
                    i class="ph-bold ph-trend-up" {} "+124 this week"
                }
            }
            div class="glass-card rounded-xl p-6 relative overflow-hidden group hover:-translate-y-1 transition-transform" {
                div class="absolute top-0 right-0 p-4 opacity-20 group-hover:opacity-40 transition-opacity" {
                    i class="ph-fill ph-vinyl-record text-6xl text-purple-500" {}
                }
                h3 class="text-slate-400 text-sm font-medium uppercase tracking-wider mb-2" { "Total Albums" }
                p class="text-4xl font-bold text-white mb-1" { "3,402" }
                p class="text-xs text-emerald-400 flex items-center gap-1" {
                    i class="ph-bold ph-trend-up" {} "+12 this week"
                }
            }
            div class="glass-card rounded-xl p-6 relative overflow-hidden group hover:-translate-y-1 transition-transform" {
                div class="absolute top-0 right-0 p-4 opacity-20 group-hover:opacity-40 transition-opacity" {
                    i class="ph-fill ph-users text-6xl text-amber-500" {}
                }
                h3 class="text-slate-400 text-sm font-medium uppercase tracking-wider mb-2" { "Total Users" }
                p class="text-4xl font-bold text-white mb-1" { "128" }
                p class="text-xs text-emerald-400 flex items-center gap-1" {
                    i class="ph-bold ph-trend-up" {} "+3 this week"
                }
            }
            div class="glass-card rounded-xl p-6 relative overflow-hidden group hover:-translate-y-1 transition-transform" {
                div class="absolute top-0 right-0 p-4 opacity-20 group-hover:opacity-40 transition-opacity" {
                    i class="ph-fill ph-headphones text-6xl text-pink-500" {}
                }
                h3 class="text-slate-400 text-sm font-medium uppercase tracking-wider mb-2" { "Active Sessions" }
                p class="text-4xl font-bold text-white flex items-center gap-3 mb-1" { 
                    "14" 
                    span class="relative flex h-3 w-3" {
                      span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-pink-400 opacity-75" {}
                      span class="relative inline-flex rounded-full h-3 w-3 bg-pink-500" {}
                    }
                }
                p class="text-xs text-slate-400 flex items-center gap-1" {
                    "Right now"
                }
            }
        }

        // Server Health & Quick Actions
        div class="grid grid-cols-1 lg:grid-cols-3 gap-6 mt-6" {
            
            // Server Health
            div class="lg:col-span-2 glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                div class="px-6 py-4 border-b border-white/5 flex items-center justify-between bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-heartbeat text-primary-400" {} "Server Health" 
                    }
                    span class="px-2.5 py-1 rounded-full text-xs font-semibold bg-emerald-500/20 text-emerald-400 border border-emerald-500/30 flex items-center gap-1.5" {
                        div class="w-1.5 h-1.5 rounded-full bg-emerald-400" {}
                        "Online"
                    }
                }
                div class="p-6 grid grid-cols-2 md:grid-cols-4 gap-6" {
                    div {
                        p class="text-slate-400 text-xs mb-1 uppercase tracking-wider font-semibold" { "Uptime" }
                        p class="text-xl font-medium text-white" { "14d 6h 22m" }
                    }
                    div {
                        p class="text-slate-400 text-xs mb-1 uppercase tracking-wider font-semibold" { "CPU Usage" }
                        p class="text-xl font-medium text-white flex items-center gap-2" { 
                            "12%" 
                            div class="flex-1 h-1.5 bg-slate-800 rounded-full overflow-hidden" {
                                div class="h-full bg-primary-500 w-[12%]" {}
                            }
                        }
                    }
                    div {
                        p class="text-slate-400 text-xs mb-1 uppercase tracking-wider font-semibold" { "RAM Usage" }
                        p class="text-xl font-medium text-white flex items-center gap-2" { 
                            "2.4 GB" 
                            div class="flex-1 h-1.5 bg-slate-800 rounded-full overflow-hidden" {
                                div class="h-full bg-amber-500 w-[45%]" {}
                            }
                        }
                    }
                    div {
                        p class="text-slate-400 text-xs mb-1 uppercase tracking-wider font-semibold" { "Last Scan" }
                        p class="text-xl font-medium text-white" { "2 mins ago" }
                    }
                }
                
                // Recent Errors
                div class="px-6 py-3 bg-black/30 border-t border-white/5 border-b border-white/5" {
                    p class="text-xs font-medium text-slate-400 uppercase tracking-wider" { "Recent Log Activity" }
                }
                div class="flex-1 p-6 space-y-3 overflow-y-auto max-h-[300px] font-mono text-sm" {
                    div class="flex gap-3 text-slate-300" {
                        span class="text-slate-500 shrink-0" { "10:42:01 AM" }
                        span class="text-emerald-400 shrink-0 w-12" { "INFO " }
                        span class="truncate" { "Library scan completed in 4.2s." }
                    }
                    div class="flex gap-3 text-slate-300" {
                        span class="text-slate-500 shrink-0" { "10:39:15 AM" }
                        span class="text-amber-400 shrink-0 w-12" { "WARN " }
                        span class="truncate" { "Failed to resolve cover art for /music/Unknown/Track01.mp3" }
                    }
                    div class="flex gap-3 text-slate-300" {
                        span class="text-slate-500 shrink-0" { "09:12:33 AM" }
                        span class="text-rose-400 shrink-0 w-12" { "ERROR" }
                        span class="truncate" { "Database connection timeout occurred during sync." }
                    }
                    div class="flex gap-3 text-slate-300" {
                        span class="text-slate-500 shrink-0" { "08:00:00 AM" }
                        span class="text-emerald-400 shrink-0 w-12" { "INFO " }
                        span class="truncate" { "Daily backup completed successfully." }
                    }
                }
            }
            
            // Actions
            div class="glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-lightning text-amber-400" {} "Quick Actions" 
                    }
                }
                div class="p-6 space-y-4" {
                    button class="w-full flex items-center justify-between p-4 rounded-lg bg-primary-600 hover:bg-primary-500 text-white transition-colors group shadow-lg shadow-primary-900/20" {
                        div class="flex items-center gap-3" {
                            i class="ph ph-arrows-clockwise text-xl group-hover:rotate-180 transition-transform duration-500" {}
                            span class="font-medium" { "Start Library Scan" }
                        }
                        i class="ph ph-caret-right text-slate-300" {}
                    }
                    
                    button class="w-full flex items-center justify-between p-4 rounded-lg bg-slate-800 hover:bg-slate-700 text-white transition-colors border border-white/5" {
                        div class="flex items-center gap-3" {
                            i class="ph ph-stop-circle text-xl text-rose-400" {}
                            span class="font-medium inline-block" { "Stop Current Scan" }
                        }
                        span class="text-xs bg-black/30 px-2 py-1 rounded text-slate-400" { "Idle" }
                    }
                    
                    button class="w-full flex items-center justify-between p-4 rounded-lg bg-slate-800 hover:bg-slate-700 text-white transition-colors border border-white/5" {
                        div class="flex items-center gap-3" {
                            i class="ph ph-broom text-xl text-amber-400" {}
                            span class="font-medium inline-block" { "Clear Image Cache" }
                        }
                        span class="text-xs text-slate-400" { "442 MB" }
                    }
                    
                    hr class="border-white/5 my-2" {}
                    
                    button class="w-full flex items-center justify-between p-4 rounded-lg bg-rose-900/40 hover:bg-rose-900/80 text-rose-200 transition-colors border border-rose-500/20" {
                        div class="flex items-center gap-3" {
                            i class="ph ph-power text-xl" {}
                            span class="font-medium inline-block" { "Restart Server" }
                        }
                    }
                }
            }
        }
    })
}
