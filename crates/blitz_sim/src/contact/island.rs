//! @explain @see 接触島(判断17)。
//! 動的剛体の連結成分であり、反復・休止と再開・並列化の論理単位である。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断17: 接触島は動的剛体の連結成分であり、島の中の反復の順序は鍵の辞書式昇順である」

#[path = "island/contact_island.rs"]
mod contact_island;
#[path = "island/island_builder.rs"]
mod island_builder;
#[path = "island/island_range.rs"]
mod island_range;
#[path = "island/island_reorder.rs"]
mod island_reorder;
#[cfg(test)]
#[path = "island/island_tests.rs"]
mod island_tests;
#[path = "island/island_union_find.rs"]
mod island_union_find;
#[path = "island/previous_islands.rs"]
mod previous_islands;

pub use contact_island::接触島;
pub use island_builder::接触島の一覧を構築する;
pub use island_range::島の拘束の添字区間;
pub use previous_islands::直前の細分の接触島List;
