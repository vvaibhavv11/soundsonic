use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn library() -> Markup {
    layout("Library Management", html! {
        div class="flex flex-col gap-6" {
            
            // Library Paths
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 flex items-center justify-between bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-hard-drives text-primary-400" {} "Media Folders" 
                    }
                    button class="bg-slate-800 hover:bg-slate-700 text-slate-300 border border-white/5 px-3 py-1.5 rounded-lg text-xs font-medium transition-colors flex items-center gap-2" {
                        i class="ph ph-plus" {} "Add Directory"
                    }
                }
                div class="p-6 overflow-x-auto" {
                    table class="w-full text-left" {
                        thead class="text-xs uppercase tracking-wider text-slate-500 border-b border-white/5" {
                            tr {
                                th class="pb-3 font-semibold" { "Path" }
                                th class="pb-3 font-semibold w-32" { "Scan Mode" }
                                th class="pb-3 font-semibold text-right" { "Actions" }
                            }
                        }
                        tbody class="text-sm divide-y divide-white/5" {
                            tr class="hover:bg-white/[0.02] transition-colors" {
                                td class="py-4 font-mono text-slate-300 flex items-center gap-3" { 
                                    i class="ph-fill ph-folder text-amber-500 text-lg" {}
                                    "/data/music/FLACs" 
                                }
                                td class="py-4" {
                                    span class="px-2 py-1 rounded text-xs tracking-wide bg-blue-500/10 text-blue-400 border border-blue-500/20" { "Inotify Watch" }
                                }
                                td class="py-4 text-right space-x-2" {
                                    button class="text-slate-400 hover:text-primary-400 transition-colors bg-black/30 p-2 rounded-md border border-white/5" title="Rescan immediately" { i class="ph ph-arrows-clockwise text-lg" {} }
                                    button class="text-slate-400 hover:text-rose-400 transition-colors bg-black/30 p-2 rounded-md border border-white/5" title="Remove" { i class="ph ph-trash text-lg" {} }
                                }
                            }
                            tr class="hover:bg-white/[0.02] transition-colors" {
                                td class="py-4 font-mono text-slate-300 flex items-center gap-3" { 
                                    i class="ph-fill ph-folder text-amber-500 text-lg" {}
                                    "/mnt/external_hdd/MP3s" 
                                }
                                td class="py-4" {
                                    span class="px-2 py-1 rounded text-xs tracking-wide bg-slate-800 text-slate-400 border border-white/10" { "Scheduled" }
                                }
                                td class="py-4 text-right space-x-2" {
                                    button class="text-slate-400 hover:text-primary-400 transition-colors bg-black/30 p-2 rounded-md border border-white/5" title="Rescan immediately" { i class="ph ph-arrows-clockwise text-lg" {} }
                                    button class="text-slate-400 hover:text-rose-400 transition-colors bg-black/30 p-2 rounded-md border border-white/5" title="Remove" { i class="ph ph-trash text-lg" {} }
                                }
                            }
                        }
                    }
                }
            }

            div class="grid grid-cols-1 lg:grid-cols-2 gap-6" {
                // Scan Controls
                div class="glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-scan text-purple-400" {} "Scan Engine" 
                        }
                    }
                    div class="p-6 flex-1 space-y-6" {
                        
                        div class="space-y-3" {
                            button class="w-full flex items-center justify-between p-4 rounded-lg bg-primary-600/20 hover:bg-primary-600/40 text-primary-300 transition-colors border border-primary-500/30 group" {
                                div class="flex items-center gap-3" {
                                    i class="ph ph-magnifying-glass text-xl group-hover:scale-110 transition-transform" {}
                                    div class="text-left" {
                                        p class="font-medium text-primary-100" { "Full Metadata Scan" }
                                        p class="text-xs text-primary-400/70" { "Scans all files and applies new tag modifications." }
                                    }
                                }
                                i class="ph ph-caret-right text-lg opacity-50" {}
                            }
                            
                            button class="w-full flex items-center justify-between p-4 rounded-lg bg-emerald-600/20 hover:bg-emerald-600/40 text-emerald-300 transition-colors border border-emerald-500/30 group" {
                                div class="flex items-center gap-3" {
                                    i class="ph ph-music-notes-plus text-xl group-hover:scale-110 transition-transform" {}
                                    div class="text-left" {
                                        p class="font-medium text-emerald-100" { "Quick Scan" }
                                        p class="text-xs text-emerald-400/70" { "Only scans for newly added or deleted files based on timestamps." }
                                    }
                                }
                                i class="ph ph-caret-right text-lg opacity-50" {}
                            }
                        }
                        
                        hr class="border-white/5" {}
                        
                        div class="space-y-4" {
                            p class="text-sm font-medium text-slate-300 mb-2" { "Scan Scheduling" }
                            label class="flex items-center gap-3 text-sm text-slate-400" {
                                input type="checkbox" checked class="w-4 h-4 rounded bg-slate-800 border-white/20 text-primary-500 focus:ring-primary-500/50" {}
                                "Enable file system watchers (inotify) for instant updates"
                            }
                            div class="flex items-center gap-3" {
                                label class="text-sm text-slate-400" { "Full scan interval:" }
                                select class="bg-black/30 border border-white/10 rounded border-white/10 px-3 py-1 text-sm text-white outline-none focus:border-primary-500" {
                                    option value="0" { "Never" }
                                    option value="24" selected { "Daily (at 3 AM)" }
                                    option value="168" { "Weekly" }
                                }
                            }
                        }
                    }
                }
                
                // Metadata Tools
                div class="glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-wrench text-amber-400" {} "Maintenance Tools" 
                        }
                    }
                    div class="p-6 flex-1 space-y-4" {
                        
                        div class="p-4 rounded-lg border border-rose-500/20 bg-rose-500/5 flex gap-4" {
                            div class="mt-0.5" { i class="ph ph-warning-circle text-xl text-rose-400" {} }
                            div {
                                h3 class="text-sm font-medium text-rose-200" { "Clean Database Orphan Links" }
                                p class="text-xs text-rose-400/70 mt-1 mb-3" { "Removes database entries for files that no longer exist on the filesystem. Use with caution." }
                                button class="px-4 py-1.5 rounded bg-rose-600/80 hover:bg-rose-500 text-white text-xs font-semibold uppercase tracking-wider transition-colors" { "Clean Orphans" }
                            }
                        }
                        
                        div class="p-4 rounded-lg border border-white/5 bg-black/20 flex gap-4" {
                            div class="mt-0.5" { i class="ph ph-image-square text-xl text-slate-400" {} }
                            div {
                                h3 class="text-sm font-medium text-slate-200" { "Rebuild Album Art Cache" }
                                p class="text-xs text-slate-500 mt-1 mb-3" { "Forces regeneration of thumbnail images and clears missing artwork cache." }
                                button class="px-4 py-1.5 rounded bg-slate-800 hover:bg-slate-700 text-slate-300 text-xs font-semibold uppercase tracking-wider transition-colors border border-white/5" { "Rebuild Art" }
                            }
                        }
                        
                        div class="p-4 rounded-lg border border-white/5 bg-black/20 flex gap-4" {
                            div class="mt-0.5" { i class="ph ph-waveform text-xl text-slate-400" {} }
                            div {
                                h3 class="text-sm font-medium text-slate-200" { "Generate Waveforms" }
                                p class="text-xs text-slate-500 mt-1 mb-3 flex items-center gap-2" { 
                                    "Pre-computes audio waveform files for faster sought-scrubbing. This is very CPU intensive." 
                                    span class="px-1.5 py-0.5 bg-indigo-500/20 border border-indigo-500/30 text-[10px] uppercase font-bold text-indigo-400 rounded" {"Coming Soon"}
                                }
                                button disabled class="px-4 py-1.5 rounded bg-slate-800/50 text-slate-600 text-xs font-semibold uppercase tracking-wider pointer-events-none border border-white/5" { "Generate" }
                            }
                        }
                    }
                }
            }
        }
    })
}
