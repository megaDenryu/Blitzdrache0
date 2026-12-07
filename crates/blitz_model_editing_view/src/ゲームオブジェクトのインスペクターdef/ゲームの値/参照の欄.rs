//! 参照の欄: 目録にある参照の欄を編集する「ほかのゲームオブジェクトへの参照」と、照らし合わせが使われていないと判定した参照を個別に外す「使われていない参照」を持つ。
//! 2つの区画の材料と木、参照の欄の操作、欄の今の名前、保存してある参照の鍵、残っている旧名の参照、選択欄の候補を子に持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断8と判断11。

#[path = "参照の欄/使われていない参照の区画の木.rs"]
mod 使われていない参照の区画の木;
#[path = "参照の欄/使われていない参照の区画の材料def.rs"]
mod 使われていない参照の区画の材料def;
#[path = "参照の欄/保存してある参照の鍵def.rs"]
mod 保存してある参照の鍵def;
#[path = "参照の欄/参照の候補def.rs"]
mod 参照の候補def;
#[path = "参照の欄/参照の候補listdef.rs"]
mod 参照の候補listdef;
#[path = "参照の欄/参照の候補mapdef.rs"]
mod 参照の候補mapdef;
#[path = "参照の欄/参照の欄の今の名前def.rs"]
mod 参照の欄の今の名前def;
#[path = "参照の欄/参照の欄の操作def.rs"]
mod 参照の欄の操作def;
#[path = "参照の欄/参照の欄の木.rs"]
mod 参照の欄の木;
#[path = "参照の欄/参照の欄の行listdef.rs"]
mod 参照の欄の行listdef;
#[path = "参照の欄/参照の欄の行の材料def.rs"]
mod 参照の欄の行の材料def;
#[path = "参照の欄/残っている旧名の参照def.rs"]
mod 残っている旧名の参照def;

pub(super) use 使われていない参照の区画の材料def::使われていない参照の区画の材料;
pub(in super::super) use 参照の候補mapdef::参照の候補Map;
pub(super) use 参照の欄の操作def::参照の欄の操作;
pub(super) use 参照の欄の行listdef::参照の欄の行List;
