use horizon_mod_sdk::{
    Mod, Registration, game,
    hud::{self, Corner, Line},
    input::{self, Event, ScreenKind},
    storage,
};

const FILE: &str = "switcher.txt";
const KEY: &str = "switcher_toggle";
const MSG_TICKS: u64 = 40;

struct Switcher {
    on: bool,
    last_block: String,
    ticks: u64,
    msg_until: u64,
    dirty: bool,
    shown: bool,
}

fn tool_kind(id: &str) -> Option<&'static str> {
    let n = id.strip_prefix("minecraft:").unwrap_or(id);
    let has = |keys: &[&str]| keys.iter().any(|k| n.contains(k));
    if n.contains("cobweb") {
        Some("sword")
    } else if has(&["leaves", "wool", "vine"]) {
        Some("shears")
    } else if n.starts_with("iron_door") || n.starts_with("iron_trapdoor") {
        Some("pickaxe")
    } else if has(&[
        "stone", "ore", "deepslate", "cobble", "obsidian", "netherrack", "brick", "andesite", "diorite",
        "granite", "basalt", "blackstone", "end_stone", "terracotta", "concrete", "iron_block",
        "gold_block", "diamond_block", "copper", "furnace", "anvil", "rail", "prismarine", "quartz",
        "tuff", "calcite", "dripstone", "sandstone", "purpur", "hopper", "cauldron", "smoker", "lantern",
    ]) {
        Some("pickaxe")
    } else if has(&[
        "log", "wood", "planks", "stem", "hyphae", "bookshelf", "chest", "barrel", "crafting_table",
        "sign", "door", "fence", "bamboo", "melon", "pumpkin", "ladder", "note_block", "jukebox",
    ]) {
        Some("axe")
    } else if has(&[
        "dirt", "grass_block", "sand", "gravel", "clay", "snow", "soul_", "mud", "podzol", "mycelium",
        "farmland", "concrete_powder",
    ]) {
        Some("shovel")
    } else {
        None
    }
}

fn tool_rank(id: &str, kind: &str) -> Option<u32> {
    let n = id.strip_prefix("minecraft:").unwrap_or(id);
    if kind == "shears" {
        return if n == "shears" { Some(1) } else { None };
    }
    let (tier, tool) = n.split_once('_')?;
    if tool != kind {
        return None;
    }
    Some(match tier {
        "netherite" => 6,
        "diamond" => 5,
        "iron" => 4,
        "stone" => 3,
        "golden" => 2,
        "wooden" => 1,
        _ => return None,
    })
}

impl Switcher {
    fn save(&self) {
        let v = if self.on { "1" } else { "0" };
        let _ = storage::set(FILE, v.as_bytes());
    }

    fn toggle(&mut self) -> String {
        self.on = !self.on;
        self.last_block.clear();
        self.save();
        self.msg_until = self.ticks + MSG_TICKS;
        self.dirty = true;
        format!("Switcher: {}", if self.on { "an" } else { "aus" })
    }

    fn switch_tool(&mut self) {
        if !self.on || !matches!(input::current_screen(), ScreenKind::Playing) {
            return;
        }
        let attacking = input::mapping("key.attack").is_some_and(|m| m.down);
        if !attacking {
            self.last_block.clear();
            return;
        }
        let Some(hit) = game::raycast(6.0) else {
            return;
        };
        if hit.block == self.last_block {
            return;
        }
        self.last_block = hit.block.clone();
        let Some(kind) = tool_kind(&hit.block) else {
            return;
        };
        let mut best: Option<(u32, u32)> = None;
        for st in input::inventory() {
            if st.slot > 8 {
                continue;
            }
            if let Some(rank) = tool_rank(&st.id, kind) {
                let better = match best {
                    Some((r, _)) => rank > r,
                    None => true,
                };
                if better {
                    best = Some((rank, st.slot));
                }
            }
        }
        if let Some((_, slot)) = best {
            let _ = input::select_hotbar(slot);
        }
    }

    fn update_hud(&mut self) {
        let show = self.ticks < self.msg_until;
        if show && self.dirty {
            let text = format!("Switcher: {}", if self.on { "an" } else { "aus" });
            hud::set_panel(Corner::TopLeft, &[Line { text, color: 0xFFFF55 }]);
            self.dirty = false;
            self.shown = true;
        } else if !show && self.shown {
            hud::clear();
            self.shown = false;
            self.dirty = false;
        }
    }
}

impl Mod for Switcher {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(KEY, "Switcher an/aus", "key.keyboard.j")?;
        let on = storage::get(FILE)
            .and_then(|v| String::from_utf8(v).ok())
            .map(|t| t.trim() != "0")
            .unwrap_or(true);
        Ok((
            Switcher { on, last_block: String::new(), ticks: 0, msg_until: 0, dirty: false, shown: false },
            Registration::new().command("switcher").on_tick(),
        ))
    }

    fn tick(&mut self, _tick: u64) {
        self.ticks += 1;
        for event in input::poll() {
            if let Event::KeyDown(name) = event {
                if name == KEY {
                    self.toggle();
                }
            }
        }
        self.switch_tool();
        self.update_hud();
    }

    fn command(&mut self, _name: &str, _args: &str) -> Result<Option<String>, String> {
        Ok(Some(self.toggle()))
    }
}

horizon_mod_sdk::export_mod!(Switcher);
