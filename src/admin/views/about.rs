use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn about() -> Markup {
    layout("About & Diagnostics", html! {
        div class="max-w-3xl mx-auto space-y-6" {
            
            // Server Identity Card
            div class="glass-card rounded-xl border border-white/5 overflow-hidden text-center p-8 space-y-4 relative" {
                div class="w-24 h-24 rounded-full bg-gradient-to-tr from-primary-500 to-indigo-600 mx-auto flex items-center justify-center border-4 border-black/40 shadow-xl shadow-primary-500/20" {
                    i class="ph-fill ph-waves text-5xl text-white" {}
                }
                div {
                    h2 class="text-2xl font-bold text-white tracking-tight" { "SoundSonic" }
                    p class="text-primary-400 font-mono text-sm mt-1" { "v0.1.0-alpha.5 (build 4f8a9b2)" }
                }
                p class="text-slate-400 text-sm max-w-lg mx-auto" {
                    "A blazing fast, lightweight Subsonic-compatible media server written in Rust."
                }
                
                div class="flex justify-center gap-4 mt-6 pt-6 border-t border-white/5" {
                    a href="#" class="text-slate-400 hover:text-white transition-colors flex flex-col items-center gap-1" {
                        i class="ph ph-github-logo text-3xl" {}
                        span class="text-xs font-medium" { "GitHub" }
                    }
                    a href="#" class="text-slate-400 hover:text-primary-400 transition-colors flex flex-col items-center gap-1" {
                        i class="ph ph-bug text-3xl" {}
                        span class="text-xs font-medium" { "Report Issue" }
                    }
                    a href="#" class="text-slate-400 hover:text-indigo-400 transition-colors flex flex-col items-center gap-1" {
                        i class="ph ph-book-open text-3xl" {}
                        span class="text-xs font-medium" { "Docs" }
                    }
                }
            }
            
            // Diagnostics
            div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                
                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h3 class="text-sm font-medium text-white flex items-center gap-2 uppercase tracking-wider" {
                            i class="ph ph-info" {} "System Details" 
                        }
                    }
                    div class="p-0" {
                        table class="w-full text-sm" {
                            tbody class="divide-y divide-white/5" {
                                tr class="hover:bg-white/[0.02]" {
                                    td class="py-3 px-6 text-slate-500" { "OS" }
                                    td class="py-3 px-6 text-slate-300 font-mono text-right" { "Linux 6.8.0-generic" }
                                }
                                tr class="hover:bg-white/[0.02]" {
                                    td class="py-3 px-6 text-slate-500" { "Architecture" }
                                    td class="py-3 px-6 text-slate-300 font-mono text-right" { "x86_64" }
                                }
                                tr class="hover:bg-white/[0.02]" {
                                    td class="py-3 px-6 text-slate-500" { "Rust Version" }
                                    td class="py-3 px-6 text-slate-300 font-mono text-right" { "rustc 1.77.0" }
                                }
                                tr class="hover:bg-white/[0.02]" {
                                    td class="py-3 px-6 text-slate-500" { "Database" }
                                    td class="py-3 px-6 text-slate-300 font-mono text-right" { "SQLite 3.45.1" }
                                }
                            }
                        }
                    }
                }
                
                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h3 class="text-sm font-medium text-white flex items-center gap-2 uppercase tracking-wider" {
                            i class="ph ph-plugs-connected" {} "API Supported Extensions" 
                        }
                    }
                    div class="p-6 text-sm" {
                        ul class="space-y-3" {
                            li class="flex items-center gap-3 text-slate-300" {
                                i class="ph-fill ph-check-circle text-emerald-400" {} "subsonic"
                            }
                            li class="flex items-center gap-3 text-slate-300" {
                                i class="ph-fill ph-check-circle text-emerald-400" {} "transcodeOffset"
                            }
                            li class="flex items-center gap-3 text-slate-300" {
                                i class="ph-fill ph-check-circle text-emerald-400" {} "podcast"
                            }
                            li class="flex items-center gap-3 text-slate-300" {
                                i class="ph-fill ph-check-circle text-emerald-400" {} "videoConversion"
                            }
                            li class="flex items-center gap-3 text-slate-300" {
                                i class="ph-fill ph-check-circle text-emerald-400" {} "playQueue"
                            }
                        }
                    }
                }
            }
        }
    })
}
