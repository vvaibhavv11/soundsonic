use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn settings() -> Markup {
    layout("System Settings", html! {
        div class="max-w-4xl mx-auto space-y-6" {
            
            // Server Network Base Settings
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-globe text-primary-400" {} "Network & Domain" 
                    }
                }
                div class="p-6 space-y-6" {
                    
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                        div class="md:col-span-2" {
                            label class="block text-sm font-medium text-slate-300 mb-1.5" { "Public Server URL" }
                            input type="url" value="https://music.home.arpa" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm font-mono" {}
                            p class="text-xs text-slate-500 mt-1.5" { "Used for generating share links and podcast enclosures." }
                        }
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5" { "Bind Port" }
                            input type="number" value="3311" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm font-mono" {}
                        }
                        
                        div class="flex items-end pb-2" {
                            label class="flex items-center gap-4 cursor-pointer" {
                                div class="relative flex items-center" {
                                    input type="checkbox" checked class="peer sr-only" {}
                                    div class="w-11 h-6 bg-slate-800 rounded-full border border-white/10 peer-checked:bg-primary-500 peer-checked:border-primary-400 transition-all" {}
                                    div class="absolute left-[3px] top-[3px] w-4.5 h-4.5 bg-white rounded-full transition-all peer-checked:translate-x-[20px] shadow-sm" {}
                                }
                                span class="text-sm font-medium text-slate-300" { "Trust Proxy Headers (X-Forwarded-For)" }
                            }
                        }
                    }
                }
            }
            
            // Security Settings
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-shield-check text-rose-400" {} "Security Limits" 
                    }
                }
                div class="p-6 space-y-6" {
                    
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                        div class="flex flex-col justify-center" {
                            label class="flex items-center gap-4 cursor-pointer" {
                                div class="relative flex items-center" {
                                    input type="checkbox" class="peer sr-only" {}
                                    div class="w-11 h-6 bg-slate-800 rounded-full border border-white/10 peer-checked:bg-rose-500 peer-checked:border-rose-400 transition-all" {}
                                    div class="absolute left-[3px] top-[3px] w-4.5 h-4.5 bg-white rounded-full transition-all peer-checked:translate-x-[20px] shadow-sm" {}
                                }
                                span class="text-sm font-medium text-slate-300" { "Allow Public Registration" }
                            }
                            p class="text-xs text-slate-500 ml-15 pl-1 mt-1" { "Users can self-provision accounts without an invite." }
                        }
                        
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Session Timeout" 
                                span class="text-xs text-slate-500" { "Days" } 
                            }
                            input type="number" value="30" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                        
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5" { "Failed Login Threshold" }
                            input type="number" value="5" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                        
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Lockout Duration" 
                                span class="text-xs text-slate-500" { "Minutes" } 
                            }
                            input type="number" value="15" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                    }
                }
            }
            
            // Storage Locations
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-database text-emerald-400" {} "Internal Storage" 
                    }
                }
                div class="p-6 space-y-6" {
                    div {
                        label class="block text-sm font-medium text-slate-300 mb-1.5" { "Temp Directory" }
                        input type="text" value="/tmp/soundsonic" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all font-mono text-sm" {}
                        p class="text-xs text-slate-500 mt-1.5" { "Used for uploading chunks, transcoding frames, and zipping downloads." }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                        div {
                            label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                "Artwork Cache Size Limit" 
                                span class="text-xs text-slate-500" { "GB" } 
                            }
                            input type="number" value="1" step="0.5" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500 transition-all text-sm" {}
                        }
                    }
                }
            }
            
            div class="flex justify-end gap-4" {
                button type="button" class="bg-primary-600 hover:bg-primary-500 text-white px-6 py-2.5 rounded-lg text-sm font-medium transition-colors shadow-lg shadow-primary-900/20 flex items-center gap-2" {
                    i class="ph ph-floppy-disk text-lg" {} "Save Settings"
                }
            }
        }
    })
}
