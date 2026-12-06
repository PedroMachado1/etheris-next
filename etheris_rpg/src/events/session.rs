use std::{collections::BTreeMap, time::Duration};

use etheris_common::Color;
use etheris_data::{emojis, items::Item, world::regions::WorldRegion};
use etheris_discord::{twilight_model::user::User, EmbedAuthor, EmbedBuilder, UserExtension};

use crate::data::Reward;

pub const END_EXPLORATION_CUSTOM_ID: &str = "__end_exploration";
pub const EXPLORATION_INACTIVITY_TIMEOUT: Duration = Duration::from_secs(180);

const MAX_TIMELINE_VISIBLE: usize = 10;
const MAX_TIMELINE_ENTRY_CHARS: usize = 140;
const MAX_DESCRIPTION_CHARS: usize = 3800;
const MAX_FIELD_CHARS: usize = 1000;

pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }

    let take_len = max_chars.saturating_sub(3);
    let mut out: String = text.chars().take(take_len).collect();
    out.push_str("...");
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplorationEndReason {
    UserEnded,
    OutOfActionPoints,
    CharacterDied,
    InactivityTimeout,
    NoEventsAvailable,
}

impl ExplorationEndReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::UserEnded => "Encerrada pelo jogador",
            Self::OutOfActionPoints => "Pontos de Ação esgotados",
            Self::CharacterDied => "Personagem morreu",
            Self::InactivityTimeout => "Tempo esgotado por inatividade",
            Self::NoEventsAvailable => "Nenhum evento disponível na região",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::UserEnded => Color::LIGHT_CYAN,
            Self::OutOfActionPoints => Color::YELLOW,
            Self::CharacterDied => Color::RED,
            Self::InactivityTimeout => Color::ORANGE,
            Self::NoEventsAvailable => Color::LIGHT_BLUE,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ExplorationSessionSummary {
    pub encounters_resolved: usize,
    pub events_ignored: usize,
    pub ap_spent: u32,
    pub ap_gained: u32,
    pub orbs_gained: i64,
    pub orbs_lost: i64,
    pub strength_xp: u32,
    pub health_xp: u32,
    pub intelligence_xp: u32,
    pub knowledge_xp: u32,
    pub battle_xp: u64,
    pub damage_taken: i32,
    pub items_gained: BTreeMap<String, (String, usize)>,
    pub items_lost: BTreeMap<String, (String, usize)>,
    pub battles_won: usize,
    pub battles_lost: usize,
    pub battles_declined: usize,
    pub quest_notes: Vec<String>,
    pub timeline: Vec<String>,
    pub total_timeline_events: usize,
}

impl ExplorationSessionSummary {
    pub fn record_timeline(&mut self, entry: impl Into<String>) {
        let entry = truncate_chars(entry.into().trim(), MAX_TIMELINE_ENTRY_CHARS);
        if entry.is_empty() {
            return;
        }
        self.total_timeline_events += 1;
        self.timeline.push(entry);
        if self.timeline.len() > 20 {
            let drain = self.timeline.len() - 20;
            self.timeline.drain(0..drain);
        }
    }

    pub fn record_item_gained(&mut self, item: &Item, quantity: usize) {
        if quantity == 0 {
            return;
        }
        let label = format!("{} {}", item.emoji, item.display_name);
        let entry = self
            .items_gained
            .entry(item.identifier.to_string())
            .or_insert((label, 0));
        entry.1 += quantity;
    }

    pub fn record_item_lost(&mut self, item: &Item, quantity: usize) {
        if quantity == 0 {
            return;
        }
        let label = format!("{} {}", item.emoji, item.display_name);
        let entry = self
            .items_lost
            .entry(item.identifier.to_string())
            .or_insert((label, 0));
        entry.1 += quantity;
    }

    pub fn record_battle_reward(&mut self, reward: &Reward) {
        if reward.orbs > 0 {
            self.orbs_gained += reward.orbs as i64;
        }
        if reward.xp > 0 {
            self.battle_xp += reward.xp as u64;
        }
        for reward_item in &reward.items {
            if reward_item.amount > 0 {
                self.record_item_gained(&reward_item.item, reward_item.amount as usize);
            }
        }
    }

    pub fn total_xp(&self) -> u64 {
        self.strength_xp as u64
            + self.health_xp as u64
            + self.intelligence_xp as u64
            + self.knowledge_xp as u64
            + self.battle_xp
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_summary_embed(
        &self,
        user: &User,
        character_name: &str,
        region: WorldRegion,
        reason: ExplorationEndReason,
        remaining_ap: u32,
        max_ap: u32,
        final_note: Option<&str>,
    ) -> EmbedBuilder {
        let mut desc_lines = Vec::new();
        if let Some(note) = final_note.filter(|s| !s.trim().is_empty()) {
            desc_lines.push(note.trim().to_string());
            desc_lines.push(String::new());
        }
        desc_lines.push(format!("**Motivo:** {}", reason.label()));
        desc_lines.push(format!("**Região:** {region}"));
        desc_lines.push(format!(
            "**Encontros resolvidos:** `{}` · **Ignorados:** `{}`",
            self.encounters_resolved, self.events_ignored
        ));
        desc_lines.push(format!(
            "**AP:** `-{}` gasto(s){} · `{}/{}` restante(s)",
            self.ap_spent,
            if self.ap_gained > 0 {
                format!(" (`+{}` ganho(s))", self.ap_gained)
            } else {
                String::new()
            },
            remaining_ap,
            max_ap
        ));

        let mut embed = EmbedBuilder::new_common()
            .set_color(reason.color())
            .set_author(EmbedAuthor {
                name: format!("🧭 Resumo da Exploração — {character_name}"),
                icon_url: Some(user.avatar_url()),
            })
            .set_description(truncate_chars(
                &desc_lines.join("\n"),
                MAX_DESCRIPTION_CHARS,
            ));

        let mut progress_lines = Vec::new();
        if self.orbs_gained > 0 || self.orbs_lost > 0 {
            let mut orb_parts = Vec::new();
            if self.orbs_gained > 0 {
                orb_parts.push(format!("+{} ◎", self.orbs_gained));
            }
            if self.orbs_lost > 0 {
                orb_parts.push(format!("-{} ◎", self.orbs_lost));
            }
            progress_lines.push(format!(
                "{} **Orbs:** {}",
                emojis::ORB,
                orb_parts.join(" · ")
            ));
        }

        let mut xp_parts = Vec::new();
        if self.strength_xp > 0 {
            xp_parts.push(format!("Força +{}", self.strength_xp));
        }
        if self.health_xp > 0 {
            xp_parts.push(format!("Vida +{}", self.health_xp));
        }
        if self.intelligence_xp > 0 {
            xp_parts.push(format!("Inteligência +{}", self.intelligence_xp));
        }
        if self.knowledge_xp > 0 {
            xp_parts.push(format!("Conhecimento +{}", self.knowledge_xp));
        }
        if self.battle_xp > 0 {
            xp_parts.push(format!("Combate +{}", self.battle_xp));
        }
        if !xp_parts.is_empty() {
            progress_lines.push(format!(
                "{} **XP ({}):** {}",
                emojis::XP,
                self.total_xp(),
                xp_parts.join(" · ")
            ));
        }
        if self.damage_taken > 0 {
            progress_lines.push(format!(
                "{} **Dano sofrido em eventos:** `{}`",
                emojis::HEALTH,
                self.damage_taken
            ));
        }
        if !progress_lines.is_empty() {
            embed = embed.add_not_inlined_field(
                "📊 Ganhos & Perdas",
                truncate_chars(&progress_lines.join("\n"), MAX_FIELD_CHARS),
            );
        }

        let total_battles = self.battles_won + self.battles_lost + self.battles_declined;
        if total_battles > 0 {
            embed = embed.add_inlined_field(
                "⚔️ Combates",
                format!(
                    "Vitórias: `{}`\nDerrotas: `{}`\nRecusados: `{}`",
                    self.battles_won, self.battles_lost, self.battles_declined
                ),
            );
        }

        if !self.items_gained.is_empty() {
            let text = self
                .items_gained
                .values()
                .map(|(label, qty)| format!("• `{qty}x` {label}"))
                .collect::<Vec<_>>()
                .join("\n");
            embed =
                embed.add_inlined_field("🎒 Itens Obtidos", truncate_chars(&text, MAX_FIELD_CHARS));
        }

        if !self.items_lost.is_empty() {
            let text = self
                .items_lost
                .values()
                .map(|(label, qty)| format!("• `{qty}x` {label}"))
                .collect::<Vec<_>>()
                .join("\n");
            embed = embed
                .add_inlined_field("💸 Itens Perdidos", truncate_chars(&text, MAX_FIELD_CHARS));
        }

        if !self.quest_notes.is_empty() {
            let text = self.quest_notes.join("\n");
            embed =
                embed.add_not_inlined_field("📜 Quests", truncate_chars(&text, MAX_FIELD_CHARS));
        }

        if !self.timeline.is_empty() {
            let hidden = self
                .total_timeline_events
                .saturating_sub(MAX_TIMELINE_VISIBLE);
            let mut lines = Vec::new();
            if hidden > 0 {
                lines.push(format!("_... e mais {hidden} acontecimento(s) anteriores_"));
            }
            let start = self.timeline.len().saturating_sub(MAX_TIMELINE_VISIBLE);
            for (idx, item) in self.timeline[start..].iter().enumerate() {
                lines.push(format!("{}. {}", hidden + idx + 1, item));
            }
            embed = embed.add_not_inlined_field(
                "📝 Linha do Tempo",
                truncate_chars(&lines.join("\n"), MAX_FIELD_CHARS),
            );
        }

        embed.add_footer_text("Use /explorar para iniciar uma nova sessão")
    }

    pub fn format_event_log_entry(
        &self,
        region: WorldRegion,
        reason: ExplorationEndReason,
    ) -> Option<String> {
        if self.encounters_resolved == 0 && self.battles_won == 0 && self.battles_lost == 0 {
            return None;
        }

        let mut parts = vec![
            format!("{} encontro(s)", self.encounters_resolved),
            format!("-{} AP", self.ap_spent),
        ];

        let net_orbs = self.orbs_gained - self.orbs_lost;
        if net_orbs > 0 {
            parts.push(format!("+{net_orbs} ◎"));
        } else if net_orbs < 0 {
            parts.push(format!("{net_orbs} ◎"));
        }

        let total_xp = self.total_xp();
        if total_xp > 0 {
            parts.push(format!("+{total_xp} XP"));
        }

        if self.battles_won > 0 {
            parts.push(format!("{} vitória(s)", self.battles_won));
        }
        if self.battles_lost > 0 {
            parts.push(format!("{} derrota(s)", self.battles_lost));
        }

        let total_items: usize = self.items_gained.values().map(|(_, q)| *q).sum();
        if total_items > 0 {
            parts.push(format!("{total_items} item(ns)"));
        }

        Some(format!(
            "Exploração em {} ({}): {}.",
            region,
            reason.label(),
            parts.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use etheris_data::items;
    use etheris_discord::twilight_model::id::Id;

    use super::*;

    fn dummy_user() -> User {
        User {
            accent_color: None,
            avatar: None,
            avatar_decoration: None,
            banner: None,
            bot: false,
            discriminator: 0,
            email: None,
            flags: None,
            global_name: Some("PlayerZ0".to_string()),
            id: Id::new(12345),
            locale: None,
            mfa_enabled: None,
            name: "playerz0".to_string(),
            premium_type: None,
            public_flags: None,
            system: None,
            verified: None,
        }
    }

    #[test]
    fn test_truncate_chars_respects_utf8_boundaries() {
        let s = "Exploração mágica com acentuação e emojis 🧭⚔️";
        let truncated = truncate_chars(s, 15);
        assert!(truncated.ends_with("..."));
        assert!(truncated.chars().count() <= 15);
        assert_eq!(truncate_chars("curto", 10), "curto");
    }

    #[test]
    fn test_format_event_log_entry_requires_resolved_activity() {
        let mut summary = ExplorationSessionSummary::default();
        assert!(summary
            .format_event_log_entry(WorldRegion::Greenagis, ExplorationEndReason::UserEnded)
            .is_none());

        summary.events_ignored = 3;
        assert!(summary
            .format_event_log_entry(WorldRegion::Greenagis, ExplorationEndReason::UserEnded)
            .is_none());

        summary.encounters_resolved = 2;
        summary.ap_spent = 2;
        summary.orbs_gained = 35;
        summary.strength_xp = 15;
        summary.battles_won = 1;
        summary.record_item_gained(&items::consumable::APPLE, 3);

        let entry = summary
            .format_event_log_entry(WorldRegion::Greenagis, ExplorationEndReason::UserEnded)
            .expect("should format entry when encounters were resolved");
        assert!(entry.contains("Greenagis"));
        assert!(entry.contains("2 encontro(s)"));
        assert!(entry.contains("-2 AP"));
        assert!(entry.contains("+35 ◎"));
        assert!(entry.contains("+15 XP"));
        assert!(entry.contains("1 vitória(s)"));
        assert!(entry.contains("3 item(ns)"));
    }

    #[test]
    fn test_build_summary_embed_caps_timeline_and_includes_fields() {
        let user = dummy_user();
        let mut summary = ExplorationSessionSummary {
            encounters_resolved: 4,
            events_ignored: 2,
            ap_spent: 4,
            orbs_gained: 80,
            orbs_lost: 10,
            strength_xp: 25,
            battle_xp: 40,
            battles_won: 1,
            battles_declined: 1,
            damage_taken: 12,
            ..Default::default()
        };
        summary.record_item_gained(&items::material::STONE, 5);
        summary.record_item_lost(&items::consumable::WATER, 1);
        summary.quest_notes.push("📜 Quest atualizada".to_string());
        for i in 1..=14 {
            summary.record_timeline(format!(
                "Acontecimento #{i} com descrição longa em português"
            ));
        }

        let built = summary
            .build_summary_embed(
                &user,
                "Kael",
                WorldRegion::Greenagis,
                ExplorationEndReason::UserEnded,
                6,
                10,
                Some("Último desfecho"),
            )
            .build();

        let desc = built.description.expect("description present");
        assert!(desc.contains("Último desfecho"));
        assert!(desc.contains("Encerrada pelo jogador"));
        assert!(desc.len() <= MAX_DESCRIPTION_CHARS * 4);

        let timeline_field = built
            .fields
            .iter()
            .find(|f| f.name == "📝 Linha do Tempo")
            .expect("timeline field present");
        assert!(timeline_field.value.contains("mais 4 acontecimento(s)"));
        assert!(timeline_field.value.contains("14. Acontecimento #14"));
        assert!(!timeline_field.value.contains("1. Acontecimento #1 "));
        assert!(timeline_field.value.chars().count() <= MAX_FIELD_CHARS);

        assert!(built.fields.iter().any(|f| f.name == "📊 Ganhos & Perdas"));
        assert!(built.fields.iter().any(|f| f.name == "⚔️ Combates"));
        assert!(built.fields.iter().any(|f| f.name == "🎒 Itens Obtidos"));
        assert!(built.fields.iter().any(|f| f.name == "💸 Itens Perdidos"));
        assert!(built.fields.iter().any(|f| f.name == "📜 Quests"));
    }
}
