use maud::{html, Markup};
use crate::admin::layout::layout;

pub async fn users() -> Markup {
    layout("Users Management", html! {
        div class="flex justify-between items-center mb-6" {
            div {
                h2 class="text-lg font-medium text-white" { "All Users" }
                p class="text-sm text-slate-400 mt-1" { "Manage server access, roles, and capabilities." }
            }
            a href="/admin/users/new" class="bg-primary-600 hover:bg-primary-500 text-white px-4 py-2 rounded-lg text-sm font-medium transition-colors shadow-lg shadow-primary-900/20 flex items-center gap-2" {
                i class="ph ph-plus-circle text-lg" {}
                "Create User"
            }
        }
        
        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
            div class="overflow-x-auto" {
                table class="w-full text-left border-collapse" {
                    thead class="bg-black/30 text-xs uppercase tracking-wider text-slate-400" {
                        tr {
                            th class="px-6 py-4 font-semibold" { "User" }
                            th class="px-6 py-4 font-semibold" { "Roles & Access" }
                            th class="px-6 py-4 font-semibold" { "Last Seen" }
                            th class="px-6 py-4 font-semibold w-24" { "Status" }
                            th class="px-6 py-4 font-semibold text-right" { "Actions" }
                        }
                    }
                    tbody class="divide-y divide-white/5 text-sm" {
                        // Admin User Row
                        tr class="hover:bg-white/[0.02] transition-colors" {
                            td class="px-6 py-4" {
                                div class="flex items-center gap-3" {
                                    div class="w-8 h-8 rounded-full bg-gradient-to-tr from-primary-500 to-primary-700 flex items-center justify-center text-xs font-bold shadow-lg shadow-primary-500/20" { "A" }
                                    div {
                                        div class="font-medium text-white flex items-center gap-2" {
                                            "admin"
                                            i class="ph-fill ph-check-circle text-emerald-400 text-xs" title="Verified" {}
                                        }
                                        div class="text-xs text-slate-500 mt-0.5" { "admin@local" }
                                    }
                                }
                            }
                            td class="px-6 py-4" {
                                div class="flex flex-wrap gap-2" {
                                    span class="px-2 py-0.5 rounded bg-amber-500/20 text-amber-400 border border-amber-500/30 text-[10px] font-bold tracking-wider" { "ADMIN" }
                                    span class="px-2 py-0.5 rounded bg-slate-800 text-slate-300 border border-white/10 text-[10px] uppercase font-medium tracking-wider" { "Stream" }
                                    span class="px-2 py-0.5 rounded bg-slate-800 text-slate-300 border border-white/10 text-[10px] uppercase font-medium tracking-wider" { "Download" }
                                    span class="px-2 py-0.5 rounded bg-slate-800 text-slate-300 border border-white/10 text-[10px] uppercase font-medium tracking-wider" { "Upload" }
                                }
                            }
                            td class="px-6 py-4 text-slate-400 text-xs" {
                                "Active now"
                            }
                            td class="px-6 py-4" {
                                span class="inline-flex items-center gap-1.5 px-2 py-1 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-400 border border-emerald-500/20" {
                                    div class="w-1.5 h-1.5 rounded-full bg-emerald-400" {} "Active"
                                }
                            }
                            td class="px-6 py-4 text-right space-x-3 text-lg font-medium" {
                                a href="/admin/users/1/edit" class="text-slate-400 hover:text-primary-400 transition-colors" title="Edit User" { i class="ph ph-note-pencil" {} }
                                button class="text-slate-400 hover:text-amber-400 transition-colors" title="Impersonate" { i class="ph ph-mask-happy" {} }
                                button class="text-slate-400 hover:text-rose-400 transition-colors" title="Disable" { i class="ph ph-prohibit" {} }
                            }
                        }
                        
                        // Guest User Row
                        tr class="hover:bg-white/[0.02] transition-colors" {
                            td class="px-6 py-4" {
                                div class="flex items-center gap-3" {
                                    div class="w-8 h-8 rounded-full bg-slate-800 border border-white/10 flex items-center justify-center text-xs font-bold text-slate-400" { "G" }
                                    div {
                                        div class="font-medium text-white" { "guest" }
                                    }
                                }
                            }
                            td class="px-6 py-4" {
                                div class="flex flex-wrap gap-2" {
                                    span class="px-2 py-0.5 rounded bg-slate-800 text-slate-300 border border-white/10 text-[10px] uppercase font-medium tracking-wider" { "Stream" }
                                }
                            }
                            td class="px-6 py-4 text-slate-400 text-xs" {
                                "2 days ago"
                            }
                            td class="px-6 py-4" {
                                span class="inline-flex items-center gap-1.5 px-2 py-1 rounded-full text-xs font-medium bg-slate-800 text-slate-400 border border-slate-700" {
                                    div class="w-1.5 h-1.5 rounded-full bg-slate-500" {} "Offline"
                                }
                            }
                            td class="px-6 py-4 text-right space-x-3 text-lg font-medium" {
                                a href="/admin/users/2/edit" class="text-slate-400 hover:text-primary-400 transition-colors" title="Edit User" { i class="ph ph-note-pencil" {} }
                                button class="text-slate-400 hover:text-amber-400 transition-colors" title="Impersonate" { i class="ph ph-mask-happy" {} }
                                button class="text-slate-400 hover:text-rose-400 transition-colors" title="Delete" { i class="ph ph-trash" {} }
                            }
                        }
                    }
                }
            }
        }
    })
}

pub async fn user_create() -> Markup {
    user_form_layout("Create New User", true)
}

pub async fn user_edit() -> Markup {
    user_form_layout("Edit User: admin", false)
}

fn user_form_layout(title_text: &str, is_new: bool) -> Markup {
    layout(title_text, html! {
        div class="max-w-4xl mx-auto" {
            // Header actions
            div class="flex items-center gap-4 mb-6" {
                a href="/admin/users" class="p-2 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-300 transition-colors border border-white/5" {
                    i class="ph ph-arrow-left text-lg" {}
                }
                div {
                    h2 class="text-xl font-medium text-white" { (title_text) }
                    p class="text-sm text-slate-400 mt-1" { "Configure account credentials, limits, and server permissions." }
                }
            }
            
            form class="space-y-6" {
                div class="grid grid-cols-1 md:grid-cols-2 gap-6" {
                    
                    // Left Column: Credentials & Limits
                    div class="space-y-6 flex flex-col" {
                        div class="glass-card rounded-xl p-6 border border-white/5" {
                            h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5" { "Credentials" }
                            div class="space-y-4" {
                                div {
                                    label class="block text-sm font-medium text-slate-300 mb-1.5" { "Username" }
                                    input type="text" value=(if!is_new{"admin"}else{""}) class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all font-mono text-sm" placeholder="e.g. music_lover" {}
                                }
                                div {
                                    label class="block text-sm font-medium text-slate-300 mb-1.5" { 
                                        "Password " 
                                        @if !is_new { span class="text-xs text-slate-500 font-normal ml-1" { "(Leave blank to keep unchanged)" } }
                                    }
                                    input type="password" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm" placeholder="••••••••" {}
                                }
                                div {
                                    label class="block text-sm font-medium text-slate-300 mb-1.5" { "Email (Optional)" }
                                    input type="email" value=(if!is_new{"admin@local"}else{""}) class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm" placeholder="user@domain.com" {}
                                }
                            }
                        }
                        
                        div class="glass-card rounded-xl p-6 border border-white/5 flex-1" {
                            h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5" { "Limits & Quotas" }
                            div class="space-y-4" {
                                div {
                                    label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                        "Max Audio Bitrate" 
                                        span class="text-slate-500 font-normal text-xs" { "Kbps" }
                                    }
                                    select class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm appearance-none" {
                                        option value="0" { "Unlimited (Direct Stream)" }
                                        option value="320" { "320 kbps (High)" }
                                        option value="192" { "192 kbps (Standard)" }
                                        option value="128" { "128 kbps (Low)" }
                                        option value="64" { "64 kbps (Cellular)" }
                                    }
                                }
                                div {
                                    label class="block text-sm font-medium text-slate-300 mb-1.5 flex justify-between" { 
                                        "Storage Quota" 
                                        span class="text-slate-500 font-normal text-xs" { "GB" }
                                    }
                                    input type="number" min="0" value="0" class="w-full bg-black/30 border border-white/10 rounded-lg px-4 py-2 text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all text-sm" {}
                                    p class="text-xs text-slate-500 mt-2" { "Set to 0 for unlimited storage (if Upload is allowed)." }
                                }
                            }
                        }
                    }
                    
                    // Right Column: Permissions
                    div class="glass-card rounded-xl p-6 border border-white/5 h-full" {
                        h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5 flex items-center justify-between" { 
                            "Permissions" 
                            i class="ph ph-shield-check text-lg text-primary-400" {}
                        }
                        
                        div class="space-y-4" {
                            // Admin Toggle
                            label class="flex items-start gap-4 p-4 rounded-lg bg-amber-500/10 border border-amber-500/20 cursor-pointer hover:bg-amber-500/20 transition-colors group" {
                                div class="relative flex items-center" {
                                    input type="checkbox" checked[(!is_new)] class="peer sr-only" {}
                                    div class="w-11 h-6 bg-slate-800 rounded-full border border-white/10 peer-checked:bg-amber-500 peer-checked:border-amber-400 transition-all" {}
                                    div class="absolute left-[3px] top-[3px] w-4.5 h-4.5 bg-white rounded-full transition-all peer-checked:translate-x-[20px] shadow-sm shadow-black/50" {}
                                }
                                div class="flex-1" {
                                    p class="text-sm font-medium text-amber-500 group-hover:text-amber-400 transition-colors" { "Administrator Privileges" }
                                    p class="text-xs text-amber-500/70 mt-1" { "Grants full access to modify server settings, manage users, and view all system logs." }
                                }
                            }
                            
                            hr class="border-white/5 my-4" {}
                            
                            // Capability Toggles
                            (capability_toggle("Stream Media", "Stream music and video", true, "ph-play-circle"))
                            (capability_toggle("Download Files", "Download original media files", true, "ph-download-simple"))
                            (capability_toggle("Upload Media", "Upload files and modify library files", !is_new, "ph-upload-simple"))
                            (capability_toggle("Create Playlists", "Create, edit, and delete playlists", true, "ph-list-dashes"))
                            (capability_toggle("Share Links", "Create public sharing links for media", !is_new, "ph-share-network"))
                            (capability_toggle("Transcoding", "Allow server-side format conversion", true, "ph-waveform"))
                            (capability_toggle("Folder Access", "See raw folder structure not just tags", true, "ph-folder"))
                        }
                    }
                }
                
                // Footer Buttons
                div class="flex items-center justify-end gap-4 mt-8 pt-6 border-t border-white/5" {
                    a href="/admin/users" class="px-5 py-2.5 rounded-lg text-sm font-medium text-slate-300 hover:text-white hover:bg-white/5 transition-colors" { "Cancel" }
                    button type="button" class="bg-primary-600 hover:bg-primary-500 text-white px-6 py-2.5 rounded-lg text-sm font-medium transition-colors shadow-lg shadow-primary-900/20 flex items-center gap-2" {
                        i class="ph ph-floppy-disk text-lg" {}
                        "Save User"
                    }
                }
            }
        }
    })
}

fn capability_toggle(title: &str, desc: &str, checked_by_default: bool, icon: &str) -> Markup {
    html! {
        label class="flex items-start gap-4 p-3 rounded-lg border border-transparent hover:bg-white/5 hover:border-white/10 cursor-pointer transition-all" {
            div class="relative flex items-center shrink-0 mt-0.5" {
                input type="checkbox" checked class="peer w-4 h-4 rounded bg-slate-800 border-white/20 text-primary-500 focus:ring-primary-500/50 appearance-none checked:bg-primary-500 checked:border-primary-500 transition-all relative overflow-hidden flex items-center justify-center
                after:content-[''] after:absolute after:w-2 after:h-2.5 after:border-b-2 after:border-r-2 after:border-white after:rotate-45 after:-translate-y-0.5 after:opacity-0 peer-checked:after:opacity-100" {}
            }
            div class="flex-1 flex gap-3" {
                i class=(format!("ph {} text-xl text-slate-400 mt-0.5", icon)) {}
                div {
                    p class="text-sm font-medium text-slate-200" { (title) }
                    p class="text-xs text-slate-500 mt-0.5" { (desc) }
                }
            }
        }
    }
}
