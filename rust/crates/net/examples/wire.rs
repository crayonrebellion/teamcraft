//! Writes messages to a file. A Swift program reads them, so the two versions can play together.
use glimmer_core::*;
use glimmer_net::*;
use std::collections::BTreeMap;

fn main() {
    use {ClientMessage as C, HostMessage as H};
    let pose = PlayerPose { yaw: 2.0, pitch: -1.0, is_sneaking: true, is_on_ground: true, is_sitting: true, ..PlayerPose::at(DVec3::new(1.5, 100.0, -7.25)) };
    let other = PlayerPose { is_flying: true, is_running: true, ..PlayerPose::at(DVec3::new(-1.5, 10.0, 7e6)) };
    let (p, q) = (BlockPosition::new(-5, 70, 900), BlockPosition::new(-4, 90, 12));
    let profile = PlayerProfile { id: "a1".into(), name: "Žućo 🐺".into(), color: 5 };
    let client = vec![C::Hello(11, "1234".into(), profile), C::Move(pose), C::Move(other), C::BreakBlock(p), C::PlaceBlock(p, Block::with(BlockKind::Lantern, 2)), C::Chat("Hello".into()), C::SetViewDistance(6),
        C::ColumnsReceived(300), C::SelectSlot(3), C::StartBreak(q), C::MoveItem(ItemPlace::chest(4), ItemPlace::armor(ArmorPart::Boots), 12), C::DropItem(3, 9), C::Make(70), C::Eat, C::OpenChest(p),
        C::CloseChest, C::WakeUp, C::Attack(70_000), C::Use(q), C::Touch(9), C::Fish(p), C::Engrave(4, Rune::Lasting), C::HitPlayer(9), C::ChangeBreed(70_000), C::Dismount, C::Hold(Some(Thing::Bone.into())),
        C::Hold(Some(BlockKind::Lantern.into())), C::Hold(None), C::Trade(9, 3), C::Breathe, C::PutDownCat, C::AskOffers(9), C::WriteName(3, "Žućo".into()), C::NamePet(77, "Pip".into())];
    let mut satchel = Satchel::default();
    let mut pick = ItemStack::of(Thing::IronPick, 1);
    pick.wear = 17;
    pick.set_rune(Rune::Bounty, 2);
    for stack in [pick, ItemStack::name_tag("Pip", 2).unwrap(), ItemStack::of(BlockKind::Stone, 40), ItemStack::of(Thing::Coal, 7)] { satchel.add(stack); }
    let mut chest = Satchel::new(Satchel::CHEST_COUNT);
    chest.add(ItemStack::of(Thing::Starglass, 5));
    let mut armor = Satchel::new(Satchel::ARMOR_COUNT);
    armor.exchange(Some(ItemStack::of(Thing::IronVest, 1)), 1);
    let entities = EntityKind::ALL.iter().enumerate().map(|(i, kind)| EntityState { condition: i as u16 * 99, coat: i as u16 * 700, ..EntityState::simple(i as u32 * 1000, *kind, i as u16 * 321, DVec3::splat(i as f64 / 3.0), i as f32) }).collect();
    let column = TerrainGenerator::new(42).make_column(ColumnPosition::new(3, -2));
    let mut vitals = Vitals::default();
    vitals.damage(3.5);
    let worn = |a: Thing, b: Thing| [Some(a.into()), None, None, Some(b.into())];
    let host = vec![H::Welcome(1, "Home".into(), true, pose, 0.5), H::Refused("Full".into()), H::Column(column.position, column.encoded().unwrap()), H::DropColumn(ColumnPosition::new(1, -1)),
        H::BlockChanged(p, BlockKind::Stone.into()), H::PlayerJoined(2, "Leo".into(), 3, pose), H::PlayerLeft(2), H::PlayersMoved([(1, pose), (700, other)].into()), H::PlacePlayer(pose), H::Chat(0, "Hi".into()),
        H::Time(0.25), H::Satchel(satchel), H::Vitals(vitals), H::Chest(p, chest), H::ChestClosed, H::Entities(entities), H::Fainted("Rest".into()), H::Glimmer(77),
        H::Effects(Effect::ALL.iter().map(|e| (*e, *e as u8 as f32)).collect()), H::World(Weather::Storm, true, 77), H::Held([(3, Thing::IronBlade.into()), (400, BlockKind::Lantern.into())].into()),
        H::Riders([(2, 90), (7, 4_000_000)].into()), H::Armor(armor), H::WornBy([(2, worn(Thing::IronHelmet, Thing::CopperBoots)), (9, [None; 4])].into()), H::Heads([(1, 7)].into()), H::SoftFall(true),
        H::OffersOf(4, Offers(vec![1, 2, 60])), H::PetNames(BTreeMap::from([(5, "Pip".into()), (9, "Mo".into())])),
        H::Leads(vec![Lead { animal: 3, player: 2, fence: BlockPosition::new(0, 0, 0) }, Lead { animal: 8, player: 0, fence: q }])];
    let mut data = vec![];
    for (side, bytes) in client.iter().map(|m| (0u8, m.encoded())).chain(host.iter().map(|m| (1u8, m.encoded()))) {
        data.push(side);
        data.extend((bytes.len() as u32).to_le_bytes());
        data.extend(bytes);
    }
    std::fs::write(std::env::args().nth(1).expect("Give the name of the file."), data).unwrap();
    println!("{} client messages and {} host messages", client.len(), host.len());
}
