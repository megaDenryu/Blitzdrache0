//! @proof @purpose @see 形map: プレハブが持つ、形の識別子から形の項目(名前・形・形ごとの更新番号)への表と、次に発行する形の識別子。
//! 形は `Arc` で持つ。自動保存のために書き手のスレッドへプレハブを複製するとき、形を複製しないためである。形が変わったかは `Arc` の番地でなく、形ごとの更新番号で見分ける。解放された番地に新しい形が置かれたときに、保存が前の塊を使い回して新しい形を黙って失わないためである。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断1・判断2、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約1。

#[path = "形map/共有される形def.rs"]
mod 共有される形def;
#[path = "形map/形mapdef.rs"]
mod 形mapdef;
#[path = "形map/形の更新番号def.rs"]
mod 形の更新番号def;
#[path = "形map/形の項目def.rs"]
mod 形の項目def;

pub use 共有される形def::共有される形;
pub use 形mapdef::形Map;
pub(crate) use 形mapdef::形の出し入れ;
pub use 形の更新番号def::形の更新番号;
pub use 形の項目def::形の項目;
