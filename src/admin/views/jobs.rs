use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn jobs() -> Markup {
    layout("Background Jobs", html! {
        div class="flex justify-between items-center mb-6" {
            div {
                h2 class="text-lg font-medium text-white" { "Job Queue" }
                p class="text-sm text-slate-400 mt-1" { "Monitor long-running tasks and scanners." }
            }
            button class="text-slate-300 hover:text-white transition-colors bg-black/30 p-2 rounded-lg border border-white/5 flex items-center gap-2" title="Refresh" { 
                i class="ph ph-arrows-clockwise text-lg" {} "Refresh" 
            }
        }
        
        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
            div class="p-6 space-y-4" {
                
                // Active Job
                div class="p-4 rounded-xl border border-primary-500/30 bg-primary-900/10 flex flex-col md:flex-row gap-4 items-center" {
                    div class="w-12 h-12 rounded-full bg-primary-500/20 text-primary-400 flex items-center justify-center shrink-0 border border-primary-500/30" {
                        i class="ph ph-magnifying-glass text-2xl animate-pulse" {}
                    }
                    div class="flex-1 w-full" {
                        div class="flex justify-between items-center mb-2" {
                            h3 class="text-sm font-medium text-primary-200" { "Library Metadata Rescan" }
                            span class="px-2 py-0.5 rounded text-[10px] uppercase font-bold tracking-wider bg-primary-500/20 text-primary-400 border border-primary-500/30" { "Running" }
                        }
                        div class="flex justify-between text-xs text-primary-400/80 mb-1" {
                            span { "Processing /music/Lossless/Pink Floyd..." }
                            span { "45%" }
                        }
                        div class="w-full h-1.5 bg-black/40 rounded-full overflow-hidden border border-white/5" {
                            div class="h-full bg-primary-500 w-[45%] relative overflow-hidden" {
                                div class="absolute inset-0 w-full h-full bg-[linear-gradient(90deg,transparent,rgba(255,255,255,0.4),transparent)] animate-[shimmer_2s_infinite]" {}
                            }
                        }
                    }
                    div class="shrink-0 flex gap-2 w-full md:w-auto mt-4 md:mt-0" {
                        button class="w-full md:w-auto px-4 py-2 rounded-lg bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 text-xs font-semibold transition-colors border border-rose-500/20" { "Cancel" }
                    }
                }
                
                // Queued Job
                div class="p-4 rounded-xl border border-white/5 bg-black/20 flex flex-col md:flex-row gap-4 items-center opacity-75 grayscale-[30%]" {
                    div class="w-12 h-12 rounded-full bg-slate-800 text-slate-400 flex items-center justify-center shrink-0 border border-white/10" {
                        i class="ph ph-image-square text-2xl" {}
                    }
                    div class="flex-1 w-full" {
                        div class="flex justify-between items-center" {
                            div {
                                h3 class="text-sm font-medium text-slate-200" { "Download Missing Artwork" }
                                p class="text-xs text-slate-400 mt-0.5" { "Queued behind Library Scan" }
                            }
                            span class="px-2 py-0.5 rounded text-[10px] uppercase font-bold tracking-wider bg-slate-800 text-slate-400 border border-white/10" { "Pending" }
                        }
                    }
                    div class="shrink-0 flex gap-2 w-full md:w-auto mt-4 md:mt-0" {
                        button class="w-full md:w-auto px-4 py-2 rounded-lg bg-rose-500/10 hover:bg-rose-500/20 text-rose-400 text-xs font-semibold transition-colors border border-rose-500/20" { "Remove" }
                    }
                }
                
                // Completed Job
                div class="p-4 rounded-xl border border-white/5 bg-black/20 flex flex-col md:flex-row gap-4 items-center" {
                    div class="w-12 h-12 rounded-full bg-emerald-500/10 text-emerald-400 flex items-center justify-center shrink-0 border border-emerald-500/20" {
                        i class="ph-fill ph-check-circle text-2xl" {}
                    }
                    div class="flex-1 w-full" {
                        div class="flex justify-between items-center" {
                            div {
                                h3 class="text-sm font-medium text-slate-200" { "Daily Database Backup" }
                                p class="text-xs text-slate-400 mt-0.5" { "Completed in 1.4s at 03:00 AM" }
                            }
                            span class="px-2 py-0.5 rounded text-[10px] uppercase font-bold tracking-wider bg-emerald-500/10 text-emerald-400 border border-emerald-500/20" { "Success" }
                        }
                    }
                }
                
                // Failed Job
                div class="p-4 rounded-xl border border-rose-500/20 bg-rose-500/5 flex flex-col md:flex-row gap-4 items-center" {
                    div class="w-12 h-12 rounded-full bg-rose-500/10 text-rose-400 flex items-center justify-center shrink-0 border border-rose-500/30" {
                        i class="ph-fill ph-warning-circle text-2xl" {}
                    }
                    div class="flex-1 w-full" {
                        div class="flex justify-between items-center" {
                            div {
                                h3 class="text-sm font-medium text-rose-200" { "Generate Waveforms" }
                                p class="text-xs text-rose-400/80 mt-0.5" { "Failed: Error running FFmpeg command on Track14.flac" }
                            }
                            span class="px-2 py-0.5 rounded text-[10px] uppercase font-bold tracking-wider bg-rose-500/20 text-rose-400 border border-rose-500/30" { "Failed" }
                        }
                    }
                    div class="shrink-0 flex gap-2 w-full md:w-auto mt-4 md:mt-0" {
                        button class="w-full md:w-auto px-4 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs font-semibold transition-colors border border-white/5" { "Retry" }
                    }
                }
            }
        }
        
        style {
            r#"
            @keyframes shimmer {
                0% { transform: translateX(-100%); }
                100% { transform: translateX(100%); }
            }
            "#
        }
    })
}
