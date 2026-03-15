use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn playback() -> Markup {
    layout("Playback & Streaming", html! {
        div class="max-w-4xl mx-auto space-y-6" {
            
            // Transcoding Settings
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-waveform text-purple-400" {} "Transcoding Rules" 
                    }
                }
                div class="p-6 space-y-6 form-group" {
                    
                    label class="flex items-center gap-4 cursor-pointer" {
                        div class="relative flex items-center" {
                            input type="checkbox" checked class="peer sr-only" {}
                            div class="w-11 h-6 bg-slate-800 rounded-full border border-white/10 peer-checked:bg-purple-500 peer-checked:border-purple-400 transition-all" {}
                            div class="absolute left-[3px] top-[3px] w-4.5 h-4.5 bg-white rounded-full transition-all peer-checked:translate-x-[20px] shadow-sm" {}
                        }
                        span class="text-sm font-medium text-slate-300" { "Enable Server-side Transcoding" }
                    }
                    
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5" { "Default Max Bitrate" }
                            select class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm appearance-none" {
                                option value="0" { "No limit (Original)" }
                                option value="320" selected { "320 kbps" }
                                option value="256" { "256 kbps" }
                                option value="192" { "192 kbps" }
                            }
                        }
                        
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5" { "Transcode Format Preference" }
                            select class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm appearance-none" {
                                option value="mp3" { "MP3 (Maximum Compatibility)" }
                                option value="opus" selected { "Opus (Best Quality/Size ratio)" }
                                option value="aac" { "AAC (Apple Devices)" }
                            }
                        }
                    }
                }
            }
            
            // Streaming Settings
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-broadcast text-sky-400" {} "Streaming Buffers" 
                    }
                }
                div class="p-6 space-y-6" {
                    
                    div class="grid grid-cols-1 md:grid-cols-3 gap-6" {
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Chunk Size" 
                                span class="text-xs text-slate-500" { "MB" } 
                            }
                            input type="number" value="1" min="1" max="10" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Buffer Threshold" 
                                span class="text-xs text-slate-500" { "Seconds" } 
                            }
                            input type="number" value="10" min="5" max="30" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Preload Next Track" 
                                span class="text-xs text-slate-500" { "Seconds" } 
                            }
                            input type="number" value="15" min="0" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                    }
                }
            }
            
            // API Compatibility
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-plugs-connected text-amber-400" {} "Subsonic API Compatibility" 
                    }
                }
                div class="p-6 space-y-4" {
                    div class="flex items-center gap-3 bg-amber-500/10 border border-amber-500/20 p-4 rounded-lg" {
                        i class="ph ph-info text-amber-500 text-xl shrink-0" {}
                        p class="text-sm text-amber-200/80" { "Changes here affect how third-party apps like DSub, Play:Sub, or Ultrasonic parse server responses." }
                    }
                    
                    label class="flex items-center gap-4 cursor-pointer mt-4" {
                        div class="relative flex items-center" {
                            input type="checkbox" class="peer sr-only" {}
                            div class="w-11 h-6 bg-slate-800 rounded-full border border-white/10 peer-checked:bg-primary-500 peer-checked:border-primary-400 transition-all" {}
                            div class="absolute left-[3px] top-[3px] w-4.5 h-4.5 bg-white rounded-full transition-all peer-checked:translate-x-[20px] shadow-sm" {}
                        }
                        span class="text-sm font-medium text-slate-300" { "Strict API Mode" }
                    }
                    p class="text-xs text-slate-500 ml-15 pl-1" { "When enabled, drops unsupported legacy fields from JSON responses. May break older clients." }
                    
                    div class="mt-4" {
                        label class="block text-sm font-medium text-slate-300 mb-1.5" { "Reported API Version" }
                        select class="w-full md:w-1/2 bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm appearance-none" {
                            option value="1.16.1" selected { "OpenSubsonic 1.16.1 (Modern)" }
                            option value="1.15.0" { "Subsonic 1.15.0 (Legacy Default)" }
                            option value="1.13.0" { "Subsonic 1.13.0 (Old Clients)" }
                        }
                    }
                }
            }
            
            div class="flex justify-end" {
                button type="button" class="bg-primary-600 hover:bg-primary-500 text-white px-6 py-2.5 rounded-lg text-sm font-medium transition-colors shadow-lg shadow-primary-900/20 flex items-center gap-2" {
                    i class="ph ph-floppy-disk text-lg" {} "Save Playback Options"
                }
            }
        }
    })
}
