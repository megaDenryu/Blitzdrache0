//! 使い回すメッシュの控え: egui の既製のメッシュ(`Arc<Mesh>`)を、点あたり画素数で物理画素へ写した使い回すUIメッシュを、元の`Arc`の実体と倍率ごとに控える型。
//! 静止した場面では、装飾の図形が描画をまたいで同じ`Arc`を返す。写しを控えれば、描画のたびに頂点を写さずに同じ使い回すUIメッシュ(同じ`Arc`)をレンダラーへ渡せ、レンダラーはそれをGPUのメモリーへ置いたままにして描く。
//! 控えのあいだは元の`Arc`を鍵として持ち続け、実体は`Arc`の番地で比べる。持ち続けないと、元のメッシュが解放された後に同じ番地へ作られた別のメッシュを同じものと取り違えるためである。
//! 写しのほかに、egui がメッシュを連結するときに読む2つの値(頂点の外接矩形と、インデックスが頂点の数より小さいか)も控える。どちらも頂点かインデックスの数に比例する走査で求めるため、描画のたびに求め直さない。
//! 使われなかった控えを捨てる単位は、メインのウインドウの変換1回と、それに続くメインでないビューポートの変換の全部である(`使われなかった控えを捨てる`)。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md`「丁.5 境目の契約」

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::epaint::Mesh;

use super::点あたり画素数;
use super::図形listの描画データへの変換::to_ui頂点;

// egui のメッシュの`Arc`を、指す先の実体と、写した倍率で比べる鍵。控えが鍵として`Arc`を持ち続けるため、番地が別のメッシュに使い直されることは無い。
struct 控えの鍵 {
    メッシュ: Arc<Mesh>,
    倍率: 点あたり画素数,
}

impl PartialEq for 控えの鍵 {
    fn eq(&self, 相手: &Self) -> bool {
        Arc::ptr_eq(&self.メッシュ, &相手.メッシュ) && self.倍率 == 相手.倍率
    }
}

impl Eq for 控えの鍵 {}

impl Hash for 控えの鍵 {
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        Arc::as_ptr(&self.メッシュ).hash(状態);
        self.倍率.hash(状態);
    }
}

/// 控えた写し: 1つの egui のメッシュを1つの倍率で写した使い回すUIメッシュと、egui が連結のときに読む2つの値の組。
pub(super) struct 控えた写し {
    写し: Arc<blitz_render::使い回すUIメッシュ>,
    外接矩形: egui::Rect,                 // 論理座標の頂点の外接矩形。egui の粗い切り捨て(`coarse_tessellation_culling`)が切り抜きと比べる
    インデックスが頂点の内側か: bool,      // どのインデックスも頂点の数より小さいか(egui の`Mesh::is_valid`)
    この変換の単位で使ったか: bool,        // 最後に`使われなかった控えを捨てる`を呼んだ後に使ったか
}

impl 控えた写し {
    fn from_eguiのメッシュ(メッシュ: &Mesh, 倍率: 点あたり画素数) -> Self {
        let 頂点一覧 = メッシュ.vertices.iter().map(|頂点| to_ui頂点(頂点, 倍率)).collect();
        Self {
            写し: Arc::new(blitz_render::使い回すUIメッシュ::from頂点とインデックス(頂点一覧, メッシュ.indices.clone())),
            外接矩形: メッシュ.calc_bounds(),
            インデックスが頂点の内側か: メッシュ.is_valid(),
            この変換の単位で使ったか: true,
        }
    }

    pub(super) fn 写し(&self) -> &Arc<blitz_render::使い回すUIメッシュ> {
        &self.写し
    }

    pub(super) fn 外接矩形(&self) -> egui::Rect {
        self.外接矩形
    }

    pub(super) fn インデックスが頂点の内側か(&self) -> bool {
        self.インデックスが頂点の内側か
    }
}

/// 使い回すメッシュの控えとは、egui の既製のメッシュを物理画素へ写した使い回すUIメッシュを、元の`Arc`の実体と倍率ごとに持つ型のことである。
#[derive(Default)]
pub(super) struct 使い回すメッシュの控え {
    控えmap: HashMap<控えの鍵, 控えた写し>,
}

impl 使い回すメッシュの控え {
    /// メインのウインドウの変換の始めに呼ぶ。前の呼び出しの後、メインのウインドウの変換とそれに続くメインでないビューポートの変換のどれでも使わなかった控えを捨て、残した控えを使っていないことにする。
    pub(super) fn 使われなかった控えを捨てる(&mut self) {
        self.控えmap.retain(|_, 控え| std::mem::replace(&mut 控え.この変換の単位で使ったか, false));
    }

    /// egui のメッシュをこの倍率で写した控えを返す。控えが無ければ写して控える。どちらでも、この変換の単位で使ったことを覚える。
    pub(super) fn 写しを用意する(&mut self, メッシュ: &Arc<Mesh>, 倍率: 点あたり画素数) -> &控えた写し {
        let 鍵 = 控えの鍵 {
            メッシュ: Arc::clone(メッシュ),
            倍率,
        };
        let 控え = self.控えmap.entry(鍵).or_insert_with(|| 控えた写し::from_eguiのメッシュ(メッシュ, 倍率));
        控え.この変換の単位で使ったか = true;
        控え
    }
}
