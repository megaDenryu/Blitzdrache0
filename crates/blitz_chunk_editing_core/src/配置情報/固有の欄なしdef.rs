//! @proof @purpose @see 固有の欄なし: 種類に固有の欄を持たない配置情報の種類(動物など)が、`配置情報格納先` の固有の欄の識別子に選ぶ型。選択肢を1つも持たないため、この型の欄も欄の変更も作れない。
//! 標準の `Infallible` を使わないのは、固有の欄の識別子が設計解釈マーカー(`MValueObject`)を持つ型であることを、トレイトの境界で求めるためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「種類ごとの配置情報格納先と拡張」の2。

use blitz_design::{MValueObject, M不変Data};

/// @proof 固有の欄なしとは、どの値も取らない固有の欄の識別子のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 固有の欄なし {}

impl M不変Data for 固有の欄なし {}
impl MValueObject for 固有の欄なし {}
