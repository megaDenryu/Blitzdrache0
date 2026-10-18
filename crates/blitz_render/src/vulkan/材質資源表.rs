//! 索引化した材質テクスチャ表の台帳と世代。担当するのは、材質とテクスチャの安定IDを1つの資源表世代の中のGPU添字へ写す
//! 唯一の経路と、完全に構築済みの世代だけを公開してフェンス通過後に退役させる寿命の規律である。
//!
//! 束の登録から公開までの流れは次のとおりである。束が読み込まれると`材質登録簿`が材質とテクスチャへ安定IDを発番して
//! CPU側の材質を保持し、その全体から新しい世代を構築して公開する。フレームは公開中の世代を束縛し、旧世代は
//! 束縛した全フレームのフェンス通過後に退役する。`材質資源表`は世代を持たずに生成され、最初の描画の先頭で、
//! それまでに追加した束の材質(0件でもよい)から最初の世代を構築して公開する。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「材質レコードとテクスチャ台帳」

#[path = "材質資源表/capacity.rs"]
pub(crate) mod capacity;
#[path = "材質資源表/fallback_usage.rs"]
pub(crate) mod fallback_usage;
#[path = "材質資源表/generation.rs"]
pub(crate) mod generation;
#[path = "材質資源表/generation_record.rs"]
pub(crate) mod generation_record;
#[path = "材質資源表/generation_resolution.rs"]
mod generation_resolution;
#[path = "材質資源表/ledger.rs"]
pub(crate) mod ledger;
#[path = "材質資源表/packer.rs"]
mod packer;
#[path = "材質資源表/record_index.rs"]
mod record_index;
#[path = "材質資源表/registration.rs"]
pub(crate) mod registration;
#[path = "材質資源表/supplier.rs"]
pub(crate) mod supplier;
#[path = "材質資源表/テクスチャid.rs"]
pub(crate) mod テクスチャid;
#[path = "材質資源表/テクスチャスロット.rs"]
mod テクスチャスロット;
#[path = "材質資源表/テクスチャ台帳.rs"]
mod テクスチャ台帳;
#[path = "材質資源表/テクスチャ指定.rs"]
pub(crate) mod テクスチャ指定;
#[path = "材質資源表/デバイス常駐供給元.rs"]
mod デバイス常駐供給元;
#[path = "材質資源表/フレーム保持状況.rs"]
mod フレーム保持状況;
#[path = "材質資源表/世代の常駐枚数.rs"]
mod 世代の常駐枚数;
#[path = "材質資源表/大域材質id.rs"]
pub(crate) mod 大域材質id;
#[path = "材質資源表/材質gpu参照.rs"]
mod 材質gpu参照;
#[path = "材質資源表/材質の登録状態.rs"]
mod 材質の登録状態;
#[path = "材質資源表/材質テクスチャ役割def.rs"]
pub(crate) mod 材質テクスチャ役割def;
#[path = "材質資源表/材質特徴集合def.rs"]
mod 材質特徴集合def;
#[path = "材質資源表/材質資源表def.rs"]
mod 材質資源表def;
#[path = "材質資源表/梱包対象材質.rs"]
pub(crate) mod 梱包対象材質;
#[path = "材質資源表/検査専用供給元.rs"]
pub(crate) mod 検査専用供給元;
#[path = "材質資源表/画像id.rs"]
pub(crate) mod 画像id;
#[path = "材質資源表/画像同一性.rs"]
mod 画像同一性;
#[path = "材質資源表/画素段の予約枠.rs"]
pub(crate) mod 画素段の予約枠;
#[path = "材質資源表/資源表世代id.rs"]
pub(crate) mod 資源表世代id;
#[path = "材質資源表/資源表世代の構築.rs"]
pub(crate) mod 資源表世代の構築;

/// レンダラーが持つ所有者と、GPU境界・描画経路が名指しする型だけを外へ見せる。
pub(crate) use capacity::テクスチャ表レイアウト容量;
pub(crate) use generation_record::世代内材質レコード;
pub(crate) use generation_resolution::世代内材質解決;
pub(crate) use 大域材質id::大域材質ID;
pub(crate) use 材質の登録状態::描画対象別の材質ID;
/// 役割の並びを直に組み立てるのは材質変種の検査だけであり、本番は`材質テクスチャ役割::全役割`を走査する。
#[cfg(test)]
pub(crate) use 材質テクスチャ役割def::役割の数;
pub(crate) use 材質テクスチャ役割def::材質テクスチャ役割;
pub(crate) use 材質特徴集合def::材質特徴集合;
pub(crate) use 材質資源表def::{書き換える重みの画像, 材質資源の作業環境, 材質資源表, 資源表世代の束縛};
pub(crate) use 資源表世代id::資源表世代ID;
