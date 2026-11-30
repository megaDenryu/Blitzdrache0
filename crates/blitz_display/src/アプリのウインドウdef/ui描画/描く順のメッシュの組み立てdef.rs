//! 描く順のメッシュの組み立て: 1回の実行の図形を egui の順のまま受け取り、頂点の多い既製のメッシュ(`Shape::Mesh`)を使い回すUIメッシュとして取り出し、その間の図形を egui に分割させて、UI描画データのメッシュを描く順に並べる型。
//! 静止した場面で、egui が既製のメッシュを出力のメッシュへ連結して写し、それをこの変換がUIの頂点へ写し、レンダラーがさらに写す、という描画のたびの写しを無くすためにある。
//!
//! 取り出した既製のメッシュは、egui が連結したときと同じ三角形を同じ順に描く。そのために、egui の連結(epaint 0.32.3 の`Tessellator::tessellate_clipped_shape`)が落とす図形をここでも落とす。
//! 落とすのは、切り抜きが正の面積を持たない図形と、粗い切り捨て(`coarse_tessellation_culling`)が有効なときに頂点の外接矩形が切り抜きと交わらない図形と、インデックスを持たない図形である。
//! インデックスが頂点の数を超えるメッシュは取り出さずに egui へ渡す。egui は連結の前の頂点を指す番号として読むため、取り出すと別の三角形になる。
//! 取り出す図形の前後の図形は、別々に egui へ分割させる。前後が同じ切り抜きとテクスチャなら egui は1つのメッシュへ連結していたが、別々のメッシュにしても描く三角形と順は同じである。
//! 切り抜きの矩形を描く・切り抜きを無視する egui のデバッグの設定が有効なときは、何も取り出さずに全部を egui へ分割させる。どちらも分割の結果の全体へ手を入れる設定だからである。
//!
//! 前提: epaint の`rayon`の機能を有効にしていない(`Cargo.lock`の epaint の依存に rayon が無い)。有効にすると egui は大きな`Shape::Vec`を連結の前にまとめてメッシュにするため、取り出すメッシュを含む`Shape::Vec`を子に分けて渡すと、egui の分け方と違うまとまりで分割される。

use std::sync::Arc;

use egui::epaint::{ClippedShape, Mesh, Shape, TessellationOptions};

use super::使い回すメッシュの控えdef::使い回すメッシュの控え;
use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;
use super::点あたり画素数;
use super::図形listの描画データへの変換;

/// 使い回すUIメッシュとして取り出す既製のメッシュの頂点の数の下限。これより少ない既製のメッシュ(egui の画像の四角形など)は、毎描画写しても費用が小さく、取り出すと描く命令が増えるだけなので egui に連結させる。
/// 装飾の図形(部品の枠・パネル枠・植物)は1つが数千から数万の頂点を持ち、この下限を大きく超える。
const 取り出す頂点の数の下限: usize = 256;

// 既製のメッシュを取り出すか。取り出すときは、egui の粗い切り捨てが有効かを持つ。
enum 既製のメッシュの扱い {
    取り出す { 粗い切り捨て: bool },
    eguiに分割させる,
}

/// 描く順のメッシュの組み立てとは、1回の実行の図形を受け取った順に、取り出す既製のメッシュと egui に分割させる図形へ振り分け、UI描画データのメッシュを描く順に並べる型のことである。
pub(super) struct 描く順のメッシュの組み立て<'a> {
    コンテキスト: &'a egui::Context,
    控え: &'a mut 使い回すメッシュの控え,
    倍率: 点あたり画素数,
    扱い: 既製のメッシュの扱い,
    分割を待つ図形list: Vec<ClippedShape>, // 次に取り出すメッシュの前までの、egui に分割させる図形
    メッシュlist: Vec<blitz_render::UIメッシュ>,
}

impl<'a> 描く順のメッシュの組み立て<'a> {
    /// その実行の点あたり画素数で並べ始める。既製のメッシュを取り出すかは、コンテキストのテッセレーションの設定から読む。
    pub(super) fn new(コンテキスト: &'a egui::Context, 控え: &'a mut 使い回すメッシュの控え, 倍率: 点あたり画素数) -> Self {
        Self {
            コンテキスト,
            控え,
            倍率,
            扱い: コンテキスト.tessellation_options(既製のメッシュの扱い::from_eguiの設定),
            分割を待つ図形list: Vec::new(),
            メッシュlist: Vec::new(),
        }
    }

    /// 図形を1つ足す。`Shape::Vec`は、取り出すメッシュを含むときだけ子に分けて同じ切り抜きで足す。
    pub(super) fn 図形を足す(&mut self, 図形: ClippedShape) {
        let ClippedShape { clip_rect: 切り抜き, shape: 形 } = 図形;
        let 粗い切り捨て = match self.扱い {
            既製のメッシュの扱い::取り出す { 粗い切り捨て } => 粗い切り捨て,
            既製のメッシュの扱い::eguiに分割させる => {
                self.分割を待つ図形list.push(ClippedShape { clip_rect: 切り抜き, shape: 形 });
                return;
            }
        };
        match 形 {
            Shape::Vec(子の形list) if 子の形list.iter().any(取り出すメッシュを含むか) => {
                for 子の形 in 子の形list {
                    self.図形を足す(ClippedShape { clip_rect: 切り抜き, shape: 子の形 });
                }
            }
            Shape::Mesh(メッシュ) if 取り出す大きさか(&メッシュ) => self.既製のメッシュを足す(切り抜き, メッシュ, 粗い切り捨て),
            形 => self.分割を待つ図形list.push(ClippedShape { clip_rect: 切り抜き, shape: 形 }),
        }
    }

    /// 残った図形を egui に分割させ、描く順に並べたメッシュをUI描画データにする。
    pub(super) fn into描画データ(mut self) -> blitz_render::UI描画データ {
        self.待っている図形を分割させる();
        blitz_render::UI描画データ { メッシュ一覧: self.メッシュlist }
    }

    // 頂点の多い既製のメッシュを、egui が連結で落とすものは落とし、インデックスが頂点の数を超えるものは egui へ渡し、それ以外を使い回すUIメッシュとして並べる。
    fn 既製のメッシュを足す(&mut self, 切り抜き: egui::Rect, メッシュ: Arc<Mesh>, 粗い切り捨て: bool) {
        let 控え = self.控え.写しを用意する(&メッシュ, self.倍率);
        if !控え.インデックスが頂点の内側か() {
            self.分割を待つ図形list.push(ClippedShape { clip_rect: 切り抜き, shape: Shape::Mesh(メッシュ) });
            return;
        }
        let 切り捨てるか = !切り抜き.is_positive() || (粗い切り捨て && !切り抜き.intersects(控え.外接矩形())) || 控え.写し().インデックス一覧().is_empty();
        if 切り捨てるか {
            return;
        }
        let 写し = Arc::clone(控え.写し());
        self.待っている図形を分割させる();
        self.メッシュlist.push(blitz_render::UIメッシュ {
            頂点とインデックス: blitz_render::UIメッシュの頂点とインデックス::使い回す(写し),
            テクスチャ識別子: 描画用のテクスチャ識別子::from_eguiの識別子と倍率(メッシュ.texture_id, self.倍率).to_uiテクスチャid(),
            シザー矩形px: 図形listの描画データへの変換::to_uiシザー矩形px(切り抜き, self.倍率),
        });
    }

    // 待っている図形を egui に分割させ、分割の結果のメッシュを並びの末尾へ足す。待っている図形が無ければ何もしない。
    fn 待っている図形を分割させる(&mut self) {
        if self.分割を待つ図形list.is_empty() {
            return;
        }
        let 図形list = self.コンテキスト.tessellate(std::mem::take(&mut self.分割を待つ図形list), self.倍率.eguiへ渡す値());
        図形listの描画データへの変換::メッシュlistへ足す(&mut self.メッシュlist, &図形list, self.倍率);
    }
}

impl 既製のメッシュの扱い {
    fn from_eguiの設定(設定: &TessellationOptions) -> Self {
        if 設定.debug_paint_clip_rects || 設定.debug_ignore_clip_rects {
            return Self::eguiに分割させる;
        }
        Self::取り出す {
            粗い切り捨て: 設定.coarse_tessellation_culling,
        }
    }
}

fn 取り出す大きさか(メッシュ: &Mesh) -> bool {
    メッシュ.vertices.len() >= 取り出す頂点の数の下限
}

fn 取り出すメッシュを含むか(形: &Shape) -> bool {
    match 形 {
        Shape::Mesh(メッシュ) => 取り出す大きさか(メッシュ),
        Shape::Vec(子の形list) => 子の形list.iter().any(取り出すメッシュを含むか),
        _ => false,
    }
}
