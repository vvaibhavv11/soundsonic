use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn logs() -> Markup {
    layout("Logs & Diagnostics", html! {
        div class="flex flex-col gap-6 h-[calc(100vh-12rem)]" {
            
            // Top Controls Row
            div class="flex flex-col md:flex-row gap-4" {
                // Filters
                div class="glass-card rounded-xl border border-white/5 p-4 flex-1 flex flex-wrap gap-4 items-center" {
                    div class="flex items-center gap-2" {
                        i class="ph ph-funnel text-slate-400" {}
                        span class="text-sm font-medium text-slate-300" { "Filters:" }
                    }
                    
                    select class="bg-black/30 border border-white/10 rounded-lg px-3 py-1.5 text-slate-300 focus:outline-none focus:border-primary-500 transition-all text-sm appearance-none min-w-[120px]" {
                        option value="all" { "All Levels" }
                        option value="info" { "INFO only" }
                        option value="warn" { "WARN & Above" }
                        option value="error" { "ERROR only" }
                    }
                    
                    input type="text" placeholder="Search logs..." class="bg-black/30 border border-white/10 rounded-lg px-3 py-1.5 text-white placeholder-slate-500 focus:outline-none focus:border-primary-500 transition-all text-sm min-w-[200px]" {}
                    
                    div class="flex-1" {} // spacer
                    
                    button class="bg-slate-800 hover:bg-slate-700 text-slate-300 border border-white/5 px-3 py-1.5 rounded-lg text-sm font-medium transition-colors flex items-center gap-2" {
                        i class="ph ph-download-simple" {} "Download Server Log"
                    }
                    button class="bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 border border-rose-500/20 px-3 py-1.5 rounded-lg text-sm font-medium transition-colors flex items-center gap-2" {
                        i class="ph ph-trash" {} "Clear"
                    }
                }
            }
            
            // Layout Split: Log Viewer | Active Sessions
            div class="flex-1 grid grid-cols-1 lg:grid-cols-3 gap-6 min-h-0" {
                
                // Log Viewer Panel (takes 2 cols)
                div class="lg:col-span-2 glass-card rounded-xl border border-white/5 flex flex-col overflow-hidden" {
                    div class="px-4 py-3 border-b border-white/5 bg-black/40 flex justify-between items-center" {
                        h3 class="text-sm font-medium text-slate-300 flex items-center gap-2" {
                            i class="ph ph-terminal-window text-emerald-400" {} "Live Tail" 
                        }
                        div class="flex items-center gap-2" {
                            span class="relative flex h-2 w-2" {
                              span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-emerald-400 opacity-75" {}
                              span class="relative inline-flex rounded-full h-2 w-2 bg-emerald-500" {}
                            }
                            span class="text-xs text-slate-500 font-medium tracking-wide uppercase" { "Auto-scrolling" }
                        }
                    }
                    div class="flex-1 p-4 bg-[#0a0f18] text-sm font-mono overflow-y-auto" {
                        div class="space-y-1" {
                            (log_line("14:02:11", "INFO", "text-blue-400", "Starting Subsonic API listener on 0.0.0.0:3311"))
                            (log_line("14:02:12", "INFO", "text-blue-400", "Connecting to SQLite database pool..."))
                            (log_line("14:02:12", "INFO", "text-blue-400", "Running pending migrations..."))
                            (log_line("14:05:43", "WARN", "text-amber-400", "Client 'DSub/5.4' requested unsupported downsample bitrates. Falling back to 128kbps."))
                            (log_line("14:09:01", "ERROR", "text-rose-400", "Failed to lookup LastFM metadata for artist 'Unknown': API timeout"))
                            (log_line("14:15:22", "INFO", "text-blue-400", "User 'admin' logged in from 192.168.1.5"))
                            (log_line("14:15:24", "INFO", "text-blue-400", "GET /rest/ping.view [200 OK] 4ms"))
                            (log_line("14:16:00", "INFO", "text-blue-400", "GET /rest/getIndexes.view [200 OK] 24ms"))
                        }
                    }
                }
                
                // Active Sessions Panel
                div class="glass-card rounded-xl border border-white/5 flex flex-col overflow-hidden" {
                    div class="px-4 py-3 border-b border-white/5 bg-black/40 flex justify-between items-center" {
                        h3 class="text-sm font-medium text-slate-300 flex items-center gap-2" {
                            i class="ph ph-users-three text-primary-400" {} "Active Sessions" 
                        }
                        span class="bg-primary-500/20 text-primary-400 text-xs font-bold px-2 py-0.5 rounded-full" { "2" }
                    }
                    div class="flex-1 overflow-y-auto divide-y divide-white/5" {
                        
                        // Session item
                        div class="p-4 hover:bg-white/[0.02] transition-colors" {
                            div class="flex justify-between items-start mb-2" {
                                div class="flex items-center gap-2" {
                                    div class="w-2 h-2 rounded-full bg-emerald-500" {}
                                    span class="font-medium text-sm text-slate-200" { "admin" }
                                }
                                span class="text-xs text-slate-500" { "10m ago" }
                            }
                            div class="space-y-1 mb-3" {
                                p class="text-xs text-slate-400 flex items-center gap-2" {
                                    i class="ph ph-laptop" {} "Web Browser (Chrome)"
                                }
                                p class="text-xs text-slate-400 font-mono" { "192.168.1.5" }
                            }
                            div class="flex gap-2" {
                                button class="flex-1 bg-slate-800 hover:bg-slate-700 text-slate-300 px-2 py-1.5 rounded text-xs font-medium transition-colors border border-white/5" { "Kill Session" }
                                button class="bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 px-2 py-1.5 rounded text-xs font-medium transition-colors border border-rose-500/20" title="Ban IP" { i class="ph ph-prohibit" {} }
                            }
                        }
                        
                        // Session item 2
                        div class="p-4 hover:bg-white/[0.02] transition-colors" {
                            div class="flex justify-between items-start mb-2" {
                                div class="flex items-center gap-2" {
                                    div class="w-2 h-2 rounded-full bg-emerald-500" {}
                                    span class="font-medium text-sm text-slate-200" { "guest" }
                                }
                                span class="text-xs text-slate-500" { "Just now" }
                            }
                            div class="space-y-1 mb-3" {
                                p class="text-xs text-slate-400 flex items-center gap-2" {
                                    i class="ph ph-device-mobile" {} "DSub / 5.4.3"
                                }
                                p class="text-xs text-slate-400 font-mono" { "10.0.0.42" }
                            }
                            div class="flex gap-2" {
                                button class="flex-1 bg-slate-800 hover:bg-slate-700 text-slate-300 px-2 py-1.5 rounded text-xs font-medium transition-colors border border-white/5" { "Kill Session" }
                                button class="bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 px-2 py-1.5 rounded text-xs font-medium transition-colors border border-rose-500/20" title="Ban IP" { i class="ph ph-prohibit" {} }
                            }
                        }
                        
                    }
                }
            }
        }
    })
}

fn log_line(time: &str, level: &str, level_color: &str, msg: &str) -> Markup {
    html! {
        div class="flex gap-3 py-0.5 hover:bg-white/5 rounded px-1 transition-colors" {
            span class="text-slate-500 shrink-0 w-20 text-xs" { (time) }
            span class=(format!("shrink-0 w-12 text-xs font-bold {}", level_color)) { (level) }
            span class="text-slate-300 break-all" { (msg) }
        }
    }
}
