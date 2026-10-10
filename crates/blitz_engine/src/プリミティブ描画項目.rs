//! プリミティブ描画項目の語彙。静的な描画片(原型・詳細段・プリミティブ添字・材質スロットID)へ、材質と可視個体区間の参照を結ぶ。
//! 1メッシュ複数材質を描くとき、可視性の単位は個体のままで描画の単位だけをプリミティブへ展開するという決定の実装がここである。
//! 片の識別は`fragment`、描くインデックス区間は`draw_range`、材質の指し方は`material_binding`、可視個体区間の参照は`visible_interval`、
//! 結んだ単位は`item`、束1つぶんの器は`list`、器へ描画対象1つぶんを積む工程は`build`にある。
//! 参照: `_doc/設計/マルチマテリアルと材質境界.md`「可視ID列の契約」

#[path = "プリミティブ描画項目/build.rs"]
mod build;
#[cfg(test)]
#[path = "プリミティブ描画項目/組み立てtest準備.rs"]
mod 組み立てtest準備;
#[cfg(test)]
#[path = "プリミティブ描画項目/組み立てtests.rs"]
mod 組み立てtests;
#[path = "プリミティブ描画項目/プリミティブ描画範囲def.rs"]
mod プリミティブ描画範囲def;
#[path = "プリミティブ描画項目/error.rs"]
mod error;
#[path = "プリミティブ描画項目/fragment.rs"]
mod fragment;
#[path = "プリミティブ描画項目/item.rs"]
mod item;
#[path = "プリミティブ描画項目/list.rs"]
mod list;
#[path = "プリミティブ描画項目/材質束縛参照def.rs"]
mod 材質束縛参照def;
#[path = "プリミティブ描画項目/可視個体区間参照def.rs"]
mod 可視個体区間参照def;

pub use プリミティブ描画範囲def::プリミティブ描画範囲;
pub use error::プリミティブ描画項目の組み立てError;
pub use fragment::静的描画片;
pub use item::プリミティブ描画項目;
pub use list::プリミティブ描画項目List;
pub use 材質束縛参照def::材質束縛参照;
pub use 可視個体区間参照def::可視個体区間参照;
