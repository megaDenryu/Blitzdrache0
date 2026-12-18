//! @purpose @explain @contract @see 変換済み使い回すメッシュの保持: egui の既製のメッシュ(`Arc<Mesh>`)を論理画素あたりの物理画素数で物理画素へ変換した使い回すUIメッシュを、元の`Arc`の実体と倍率ごとに保持する型。
//! 静止した場面では、装飾の図形が描画をまたいで同じ`Arc`を返す。変換した結果を保持すれば、描画のたびに頂点をコピーせずに同じ使い回すUIメッシュ(同じ`Arc`)をレンダラーへ渡せ、レンダラーはそれをGPUメモリに配置したままにして描く。
//! 保持のあいだは元の`Arc`を鍵として持ち続け、実体は`Arc`の番地で比べる。持ち続けないと、元のメッシュが解放された後に同じ番地へ作られた別のメッシュを同じものと取り違えるためである。
//! 変換したメッシュのほかに、egui がメッシュを連結するときに読む2つの値(頂点の外接矩形と、インデックスが頂点配列の範囲内か)も保持する。どちらも頂点かインデックスの数に比例する走査で求めるため、描画のたびに求め直さない。
//! 使われなかったものを捨てる単位は、メインのウインドウの変換1回と、それに続くメインでないビューポートの変換の全部である(`使われなかった変換済みメッシュを捨てる`)。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md`「丁.5 境目の契約」

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::epaint::Mesh;

use super::図形listの描画データへの変換::to_ui頂点;
use super::論理画素あたりの物理画素数;

// @explain @contract egui のメッシュの`Arc`を、指す先の実体と、変換した倍率で比べる鍵。保持が鍵として`Arc`を持ち続けるため、番地が別のメッシュに使い直されることは無い。
struct 変換元の鍵 {
    メッシュ: Arc<Mesh>,
    倍率: 論理画素あたりの物理画素数,
}

impl PartialEq for 変換元の鍵 {
    fn eq(&self, 相手: &Self) -> bool {
        Arc::ptr_eq(&self.メッシュ, &相手.メッシュ) && self.倍率 == 相手.倍率
    }
}

impl Eq for 変換元の鍵 {}

impl Hash for 変換元の鍵 {
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        Arc::as_ptr(&self.メッシュ).hash(状態);
        self.倍率.hash(状態);
    }
}

/// @explain 変換済みの使い回すメッシュ: 1つの egui のメッシュを1つの倍率で変換した使い回すUIメッシュと、egui が連結のときに読む2つの値の組。
pub(super) struct 変換済みの使い回すメッシュ {
    使い回すメッシュ: Arc<blitz_render::使い回すUIメッシュ>,
    外接矩形: egui::Rect,                   // 論理座標の頂点の外接矩形。egui の範囲外の事前除外(`coarse_tessellation_culling`)が切り抜きと比べる
    インデックスが頂点配列の範囲内か: bool, // どのインデックスも頂点の数より小さいか(egui の`Mesh::is_valid`)
    今回の変換で使ったか: bool,             // 最後に`使われなかった変換済みメッシュを捨てる`を呼んだ後の、メインとメインでないビューポートの変換で使ったか
}

impl 変換済みの使い回すメッシュ {
    fn from_eguiのメッシュ(メッシュ: &Mesh, 倍率: 論理画素あたりの物理画素数) -> Self {
        let 頂点list = メッシュ.vertices.iter().map(|頂点| to_ui頂点(頂点, 倍率)).collect();
        Self {
            使い回すメッシュ: Arc::new(blitz_render::使い回すUIメッシュ::from頂点とインデックス(頂点list, メッシュ.indices.clone())),
            外接矩形: メッシュ.calc_bounds(),
            インデックスが頂点配列の範囲内か: メッシュ.is_valid(),
            今回の変換で使ったか: true,
        }
    }

    pub(super) fn 使い回すメッシュ(&self) -> &Arc<blitz_render::使い回すUIメッシュ> {
        &self.使い回すメッシュ
    }

    pub(super) fn インデックスが頂点配列の範囲内か(&self) -> bool {
        self.インデックスが頂点配列の範囲内か
    }
}

/// @explain 変換済み使い回すメッシュの保持とは、egui の既製のメッシュを物理画素へ変換した使い回すUIメッシュを、元の`Arc`の実体と倍率ごとに持つ型のことである。
#[derive(Default)]
pub(super) struct 変換済み使い回すメッシュの保持 {
    変換済みmap: HashMap<変換元の鍵, 変換済みの使い回すメッシュ>,
}

impl 変換済み使い回すメッシュの保持 {
    /// @explain @contract メインのウインドウの変換の始めに呼ぶ。前の呼び出しの後、メインのウインドウの変換とそれに続くメインでないビューポートの変換のどれでも使わなかったものを捨て、残したものを使っていないことにする。
    pub(super) fn 使われなかった変換済みメッシュを捨てる(&mut self) {
        self.変換済みmap.retain(|_, 変換済み| std::mem::replace(&mut 変換済み.今回の変換で使ったか, false));
    }

    /// @explain egui のメッシュをこの倍率で変換したものを保持していれば、その頂点の外接矩形を返す。保持していなければ`None`を返す。使ったことにはしない。
    pub(super) fn find外接矩形(&self, メッシュ: &Arc<Mesh>, 倍率: 論理画素あたりの物理画素数) -> Option<egui::Rect> {
        let 鍵 = 変換元の鍵 {
            メッシュ: Arc::clone(メッシュ), 倍率
        };
        self.変換済みmap.get(&鍵).map(|変換済み| 変換済み.外接矩形)
    }

    /// @explain egui のメッシュをこの倍率で変換したものを返す。保持していなければ変換して保持する。どちらでも、今回の変換で使ったことを覚える。
    pub(super) fn 変換済みのメッシュを用意する(&mut self, メッシュ: &Arc<Mesh>, 倍率: 論理画素あたりの物理画素数) -> &変換済みの使い回すメッシュ {
        let 鍵 = 変換元の鍵 {
            メッシュ: Arc::clone(メッシュ), 倍率
        };
        let 変換済み = self.変換済みmap.entry(鍵).or_insert_with(|| 変換済みの使い回すメッシュ::from_eguiのメッシュ(メッシュ, 倍率));
        変換済み.今回の変換で使ったか = true;
        変換済み
    }
}
