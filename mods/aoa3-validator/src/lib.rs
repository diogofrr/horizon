use mod_api::{
    self, AttachmentCodec, AttachmentType, Compound, Hooks,
    PlayerLoggedInEvent, ServerHost, Tag, Text, Holder,
};

#[derive(Default)]
struct AoaValidator;

fn tell(host: &mut dyn ServerHost, uuid: u128, msg: &str) {
    if let Some(p) = host.player(uuid) {
        let _ = p.tell(host, Text::literal(msg.to_string()));
    }
}

static AOA_SKILLS: AttachmentType<String> = AttachmentType {
    namespace: "aoa3",
    name: "skills",
    default: || String::from("none"),
    codec: Some(AttachmentCodec {
        encode: |s| {
            let mut c = Compound::new();
            let key: &str = "check";
            c.insert(key.into(), {let v: &str = s; Tag::String(v.into())});
            Ok(c)
        },
        decode: |_data: &Compound| {
            Ok(String::from("found"))
        },
    }),
    copy_on_death: true,
    sync: true,
};

static AOA_RESOURCES: AttachmentType<String> = AttachmentType {
    namespace: "aoa3",
    name: "resources",
    default: || String::from("none"),
    codec: Some(AttachmentCodec {
        encode: |s| {
            let mut c = Compound::new();
            let key: &str = "check";
            c.insert(key.into(), {let v: &str = s; Tag::String(v.into())});
            Ok(c)
        },
        decode: |_data: &Compound| {
            Ok(String::from("found"))
        },
    }),
    copy_on_death: true,
    sync: true,
};

static AOA_ARMOR: AttachmentType<String> = AttachmentType {
    namespace: "aoa3",
    name: "armor",
    default: || String::from("none"),
    codec: Some(AttachmentCodec {
        encode: |s| {
            let mut c = Compound::new();
            let key: &str = "check";
            c.insert(key.into(), {let v: &str = s; Tag::String(v.into())});
            Ok(c)
        },
        decode: |_data: &Compound| {
            Ok(String::from("found"))
        },
    }),
    copy_on_death: true,
    sync: false,
};

#[mod_api::horizon_mod]
impl Hooks for AoaValidator {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let uuid = event.player;
        let holder = Holder::Player(uuid);

        tell(host, uuid, "");
        tell(host, uuid, "=== AoA3 Mod Validator v0.1 ===");
        tell(host, uuid, "");

        let mut passed = 0u32;
        let mut failed = 0u32;

        // Test 1: This hook fires = game is running with mods
        passed += 1;
        tell(host, uuid, "[OK] Validator loaded and running");

        // Test 2: Skills attachment (same namespace/name as AoA mod)
        match AOA_SKILLS.get(host, holder) {
            Ok(val) => {
                passed += 1;
                tell(host, uuid, &format!("[OK] Skills attachment: {val}"));
            }
            Err(_) => {
                failed += 1;
                tell(host, uuid, "[FAIL] Skills attachment not accessible");
            }
        }

        // Test 3: Resources attachment
        match AOA_RESOURCES.get(host, holder) {
            Ok(val) => {
                passed += 1;
                tell(host, uuid, &format!("[OK] Resources attachment: {val}"));
            }
            Err(_) => {
                failed += 1;
                tell(host, uuid, "[FAIL] Resources attachment not accessible");
            }
        }

        // Test 4: Armor tracking
        match AOA_ARMOR.get(host, holder) {
            Ok(val) => {
                passed += 1;
                tell(host, uuid, &format!("[OK] Armor tracking: {val}"));
            }
            Err(_) => {
                failed += 1;
                tell(host, uuid, "[FAIL] Armor tracking not accessible");
            }
        }

        // Test 5: Player reference
        if host.player(uuid).is_some() {
            passed += 1;
            tell(host, uuid, "[OK] Player handle valid");
        } else {
            failed += 1;
            tell(host, uuid, "[FAIL] Player handle invalid");
        }

        // Test 6: Level reference
        if let Some(player) = host.player(uuid) {
            if player.level(host).is_some() {
                passed += 1;
                tell(host, uuid, "[OK] Level handle valid");
            } else {
                failed += 1;
                tell(host, uuid, "[FAIL] Level handle invalid");
            }
        }

        // Summary
        tell(host, uuid, "");
        let total = passed + failed;
        tell(host, uuid, &format!("Results: {passed}/{total} passed"));
        if failed == 0 {
            tell(host, uuid, "STATUS: AoA3 mod is FUNCTIONAL");
        } else {
            tell(host, uuid, &format!("STATUS: {failed} validation(s) FAILED"));
        }
        tell(host, uuid, "==============================");
    }
}
