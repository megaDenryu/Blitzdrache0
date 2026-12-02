//! UVの層の控え: UV のパネルが描く線と点を、同じ元(選んだ UV の層か、積み重ねの一番上)と同じ結果のメッシュのあいだ共有する値。結果のメッシュと、そのメッシュが UV の属性として持つ UV の列を共有して持ち、島の列は島を選ぶ操作のときだけ控えが持つ結果のメッシュから求める。
//! UV の列をメッシュと並べて持つのは、読むたびにメッシュの属性を探し直さず、「メッシュが UV の属性を持つ」ことを作った時点の1回だけで確認するためである。
//! 使い回すかは、元と、結果のメッシュの `Arc` の同一性で決める(`同じ元とメッシュか`)。画像だけを変えるコマンドはファイルの更新番号を進めるが、メッシュの `Arc` を替えないので、テクスチャを塗るたびに線を作り直さない。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断6・判断11と、節「U9 の大佐の決め(2026-11-26)」の「塗るモードの UV の線の元」。
use super::uvの図形::calc面の図形list;
use super::uvの層の控えの元def::UVの層の控えの元;
use super::uvの線分def::UVの線分;
use super::uvの重なりの除去::{iter重なりを除いた位置, iter重なりを除いた線分};
use super::映しているuvの層def::映しているUVの層;
use super::映しているファイルの有効なuvの層def::映しているファイルの有効なUVの層;
use crate::映しているファイルdef::映しているファイル;
use blitz_design::M共有される不変Data;
use blitz_model_editing_core::{UVの位置, 位相つきのメッシュ, 面の角のUVList, 面の角の番号};
use sengen_egui::図形;
use std::collections::BTreeSet;
use std::sync::Arc;

/// 元と、その結果のメッシュで決まる、結果のメッシュと、そのメッシュの UV の列と、描画用の点・線分。
/// 等しさは、元と、メッシュの `Arc` が同じ実体かだけで決め、中身が等しいかは見ないので、これを持つ値の等しさは保守的である(等しいと答えたら必ず等しく、中身が同じでも別の `Arc` なら等しくないと答える)。
#[derive(Debug)]
pub(super) struct UVの層の控え {
    元: UVの層の控えの元,
    結果のメッシュ: Arc<位相つきのメッシュ>, // 控えのもとになった結果のメッシュ。使い回すかを `Arc` の同一性で見分ける
    結果のuvlist: Arc<面の角のUVList>,       // 結果のメッシュが UV の属性として持つ列を共有したもの
    線分list: Vec<UVの線分>,
    位置list: Vec<UVの位置>,
}

impl M共有される不変Data for UVの層の控え {}

impl PartialEq for UVの層の控え {
    fn eq(&self, 相手: &Self) -> bool {
        self.同じ元とメッシュか(相手.元, &相手.結果のメッシュ)
    }
}

impl UVの層の控え {
    /// 映しているファイルで確認した有効な UV の層から、その層が置いた UV を読める結果があれば作る。読めなければ無い。
    pub(super) fn find(有効な層: &映しているファイルの有効なUVの層<'_, '_>) -> Option<Self> {
        let 結果 = 有効な層.find_uvを置いた結果()?;
        Self::from元とメッシュ(UVの層の控えの元::選んだUVの層(有効な層.選んだ層()), 結果.共有メッシュ())
    }

    /// 映しているファイルの積み重ねの一番上の結果から、その結果が UV の属性を持てば作る。持たなければ(UV の層が無いか、まだ投影していない)無い。
    pub(super) fn find積み重ねの一番上(ファイル: &映しているファイル<'_>) -> Option<Self> {
        Self::from元とメッシュ(UVの層の控えの元::積み重ねの一番上, ファイル.find層の計算の結果の共有メッシュ(None)?)
    }

    // 元と、その結果のメッシュから作る。メッシュが UV の属性を持たなければ無い。
    fn from元とメッシュ(元: UVの層の控えの元, メッシュ: &Arc<位相つきのメッシュ>) -> Option<Self> {
        let 結果のuvlist = Arc::clone(メッシュ.属性map().共有しているuvlist()?);
        let 層 = 映しているUVの層::fromメッシュとuvlist(メッシュ, 結果のuvlist.uvlist());
        let 数 = 層.面の角の数();
        let 線分list = iter重なりを除いた線分(層.iter面の線分(), 数).collect();
        let 位置list = iter重なりを除いた位置(層.iter_uvを置いた面の角().map(|角| 角.位置()), 数).collect();
        Some(Self {
            元,
            結果のメッシュ: Arc::clone(メッシュ),
            結果のuvlist,
            線分list,
            位置list,
        })
    }

    /// 控えの元。
    pub(super) fn 元(&self) -> UVの層の控えの元 {
        self.元
    }

    /// この控えが、渡した元と、渡した結果のメッシュ(同じ `Arc`)から作ったものか。真なら、控えをそのまま使い回せる。
    pub(super) fn 同じ元とメッシュか(&self, 元: UVの層の控えの元, メッシュ: &Arc<位相つきのメッシュ>) -> bool {
        self.元 == 元 && Arc::ptr_eq(&self.結果のメッシュ, メッシュ)
    }

    /// この控えが、映しているファイルの今の積み重ねの一番上の結果から作ったものか。
    pub(super) fn ファイルの今の一番上の控えか(&self, ファイル: &映しているファイル<'_>) -> bool {
        ファイル.find層の計算の結果の共有メッシュ(None).is_some_and(|メッシュ| self.同じ元とメッシュか(UVの層の控えの元::積み重ねの一番上, メッシュ))
    }

    /// 控えが持つ結果の、UV を置いた層。
    pub(super) fn 映している層(&self) -> 映しているUVの層<'_> {
        映しているUVの層::fromメッシュとuvlist(&self.結果のメッシュ, self.結果のuvlist.uvlist())
    }

    pub(super) fn calc図形list(&self, 選んだ位置: &[UVの位置]) -> Vec<図形> {
        calc面の図形list(self.線分list.iter().copied(), self.位置list.iter().copied(), 選んだ位置.iter().copied())
    }

    /// 面の UV の線だけの図形。面の角の点は描かない。テクスチャを塗るモードで、下地の画像の上に重ねる。
    pub(super) fn calc線の図形list(&self) -> Vec<図形> {
        calc面の図形list(self.線分list.iter().copied(), std::iter::empty(), std::iter::empty())
    }

    pub(super) fn calc仮に動かした図形list(&self, 移動: super::動かす面の角def::UVの仮の移動<'_>) -> Vec<図形> {
        self.映している層().calc仮に動かした図形list(移動)
    }

    // 島を選ぶ操作(押したときと、囲んで離したとき)のたびに島の列を求める。毎フレームは呼ばれないので、控えに書き込んで持たない。
    pub(super) fn calc島の面の角set(&self, 拾った面の角set: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の番号> {
        self.映している層().calc島list().iter().filter(|島| 島.iter().any(|角| 拾った面の角set.contains(角))).flatten().copied().collect()
    }
}

/// 選択を替えたときだけ求め、ドラッグと視点の操作で共有する強調点の位置。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct 選んだUVの位置List(Vec<UVの位置>);

impl M共有される不変Data for 選んだUVの位置List {}

impl 選んだUVの位置List {
    /// 強調する点の位置の列から作る。
    pub(super) fn new(位置list: Vec<UVの位置>) -> Self {
        Self(位置list)
    }

    /// 強調する点の位置の列。
    pub(super) fn 位置list(&self) -> &[UVの位置] {
        &self.0
    }
}
