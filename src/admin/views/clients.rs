use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn clients() -> Markup {
    layout("API Clients & Tokens", html! {
        div class="flex flex-col gap-6" {
            
            div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                div class="px-6 py-4 border-b border-white/5 flex items-center justify-between bg-black/20" {
                    h2 class="text-lg font-medium text-white flex items-center gap-2" {
                        i class="ph ph-devices text-primary-400" {} "Connected Clients" 
                    }
                    div class="flex gap-2" {
                        span class="px-3 py-1 rounded bg-slate-800 text-slate-400 border border-white/5 text-xs font-medium" { "Token Auth Enabled" }
                    }
                }
                div class="p-6 overflow-x-auto" {
                    table class="w-full text-left" {
                        thead class="bg-transparent text-xs uppercase tracking-wider text-slate-500 border-b border-white/5" {
                            tr {
                                th class="pb-3 font-semibold" { "Client Name" }
                                th class="pb-3 font-semibold" { "Version" }
                                th class="pb-3 font-semibold" { "Owner / User" }
                                th class="pb-3 font-semibold" { "Last Used" }
                                th class="pb-3 font-semibold text-right" { "Actions" }
                            }
                        }
                        tbody class="text-sm divide-y divide-white/5" {
                            tr class="hover:bg-white/[0.02] transition-colors" {
                                td class="py-4 text-slate-300 font-medium flex items-center gap-3" { 
                                    i class="ph ph-device-mobile text-xl text-indigo-400" {}
                                    "Ultrasonic" 
                                }
                                td class="py-4 text-slate-400" { "3.0.0-git" }
                                td class="py-4 text-slate-300" { "admin" }
                                td class="py-4 text-slate-400" { "2 hours ago" }
                                td class="py-4 text-right" {
                                    button class="text-rose-400 hover:text-rose-300 transition-colors bg-rose-500/10 p-2 rounded-md border border-rose-500/20 text-xs font-medium flex items-center gap-2 ml-auto" title="Revoke access" { 
                                        i class="ph ph-key" {} "Revoke Token" 
                                    }
                                }
                            }
                            tr class="hover:bg-white/[0.02] transition-colors" {
                                td class="py-4 text-slate-300 font-medium flex items-center gap-3" { 
                                    i class="ph ph-browser text-xl text-sky-400" {}
                                    "WebPlayer" 
                                }
                                td class="py-4 text-slate-400" { "1.0.0" }
                                td class="py-4 text-slate-300" { "admin" }
                                td class="py-4 text-slate-400" { "Right now" }
                                td class="py-4 text-right" {
                                    button class="text-rose-400 hover:text-rose-300 transition-colors bg-rose-500/10 p-2 rounded-md border border-rose-500/20 text-xs font-medium flex items-center gap-2 ml-auto" title="Revoke access" { 
                                        i class="ph ph-key" {} "Revoke Token" 
                                    }
                                }
                            }
                            tr class="hover:bg-white/[0.02] transition-colors text-slate-500" {
                                td class="py-4 font-medium flex items-center gap-3" { 
                                    i class="ph ph-car text-xl" {}
                                    "Android Auto Sub" 
                                }
                                td class="py-4" { "1.2" }
                                td class="py-4" { "guest" }
                                td class="py-4" { "6 months ago" }
                                td class="py-4 text-right" {
                                    button class="text-rose-400 hover:text-rose-300 transition-colors bg-rose-500/10 p-2 rounded-md border border-rose-500/20 text-xs font-medium flex items-center gap-2 ml-auto" title="Revoke access" { 
                                        i class="ph ph-key" {} "Revoke Token" 
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}
