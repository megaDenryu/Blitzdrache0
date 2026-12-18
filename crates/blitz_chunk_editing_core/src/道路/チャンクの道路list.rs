//! @explain @contract @see チャンクの道路List: 1チャンクが持つ道路の集まり。道路listの順が道路の番号であり、道路を削除すると後ろの番号が1つ前へ詰まる。
//! 道路どうしの接続は持たない。分岐は、先頭の制御点を分かれ元と同じ位置に置いた別の道路で表す。
//! 書き換える操作は新しい値を返し、元の値を書き換えない。番号の範囲は呼び出し側(道路の変更の検査)が先に確認する。
//! 道路listは、範囲の高さを全ての道路に合わせて切土盛土する工程と、範囲の泥を再ベイクする工程も持つ(操作の契約(道路)の10と11)。どちらも道路はlistの順に重ね、制御点が2つ未満の道路は飛ばす。被覆に無い格子点(道路の泥の範囲の外の手塗りなど)の材質は変えない。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;

use super::{チャンクの道路, 泥の焼き直しの前, 範囲の格子点の位置, 覆った格子点, 道路の泥の被覆, 道路の番号};
use crate::地表材質::{層の重み, 材質の前の重み};
use crate::{チャンクの格子点の範囲, 世界の材質の格子, 世界の高さの格子, 格子点の矩形, 造成の前の高さ};

/// @explain チャンクの道路Listとは、1チャンクが持つ道路を、道路の番号の順に並べたもののことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct チャンクの道路List {
    道路list: Vec<チャンクの道路>,
}

impl M不変Data for チャンクの道路List {}
impl MValueObject for チャンクの道路List {}

impl チャンクの道路List {
    /// @explain 道路を1本も持たないlist。道路の区画を持たないチャンクと、新しいファイルのチャンクの道路listである。
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn from道路list(道路list: Vec<チャンクの道路>) -> Self {
        Self { 道路list }
    }

    /// @explain 道路の番号の順に並べたlist。
    pub fn 道路list(&self) -> &[チャンクの道路] {
        &self.道路list
    }

    pub fn 本数(&self) -> usize {
        self.道路list.len()
    }

    /// @explain 番号の道路。番号がlistの外なら無い。
    pub fn 道路(&self, 番号: 道路の番号) -> Option<&チャンクの道路> {
        self.道路list.get(番号.添字())
    }

    // @explain 末尾へ道路を足したlistと、足した道路の番号。
    pub(crate) fn 末尾へ道路を足したlist(&self, 道路: チャンクの道路) -> (Self, 道路の番号) {
        let mut 道路list = self.道路list.clone();
        道路list.push(道路);
        let 番号 = 道路の番号::new(道路list.len() - 1);
        (Self { 道路list }, 番号)
    }

    // @explain @contract 番号の位置へ道路を挿し戻したlist。削除の取り消しに使う。前提: 番号は0以上で本数以下である。
    pub(crate) fn 道路を挿し戻したlist(&self, 番号: 道路の番号, 道路: チャンクの道路) -> Self {
        let mut 道路list = self.道路list.clone();
        道路list.insert(番号.添字(), 道路);
        Self { 道路list }
    }

    // @explain @contract 番号の道路を除いたlistと、除いた道路。前提: 番号はlistの中にある。
    pub(crate) fn 道路を除いたlist(&self, 番号: 道路の番号) -> (Self, チャンクの道路) {
        let mut 道路list = self.道路list.clone();
        let 除いた = 道路list.remove(番号.添字());
        (Self { 道路list }, 除いた)
    }

    // @explain @contract 番号の道路を置き換えたlist。前提: 番号はlistの中にある。
    pub(crate) fn with道路(&self, 番号: 道路の番号, 道路: チャンクの道路) -> Self {
        let mut 道路list = self.道路list.clone();
        道路list[番号.添字()] = 道路;
        Self { 道路list }
    }

    // @explain @contract 範囲の格子点の高さを切土盛土した格子と、範囲の矩形の前の高さを返す。前提: 切土盛土の検査(標本の高さが単精度に収まる)を通っている。
    pub(crate) fn 範囲の高さを切土盛土する(&self, 範囲: &チャンクの格子点の範囲, 高さ: 世界の高さの格子) -> (世界の高さの格子, 造成の前の高さ) {
        let 矩形 = 格子点の矩形::範囲の矩形(範囲);
        let 前の高さlist = 高さ.矩形の高さを切り出す(&矩形);
        let mut 高さlist = 前の高さlist.clone();
        let 位置 = 範囲の格子点の位置::from範囲(範囲);
        for 切土盛土 in self.道路list().iter().filter_map(|道路| 道路.calc切土盛土()) {
            for (番号, 格子点の高さ) in 位置.iter番号().zip(高さlist.iter_mut()) {
                let 求めた高さ = 切土盛土.calc格子点の高さ(位置.番号の位置(番号), 大域メートル::fromメートル(*格子点の高さ));
                *格子点の高さ = 求めた高さ
                    .try_toメートル()
                    .unwrap_or_else(|エラー| panic!("切土盛土の高さは標本の高さと今の高さの間にあり単精度に収まるという前提が破られた: {エラー}"));
            }
        }
        let 前 = 造成の前の高さ::from矩形の高さ(前の高さlist, 矩形.clone());
        (高さ.矩形へ高さを書き戻した格子を返す(&矩形, &高さlist), 前)
    }

    // @explain @purpose @contract 範囲の泥を再ベイクした格子と、新しい泥の被覆と再ベイクする前の重みと泥の被覆の組を返す。組にするのは、世界の地表の材質を書き換える変換としてそのまま渡せるためである。前提: 被覆の番号は範囲の格子点の数より小さい(保存の形が読むときに確認する)。
    pub(crate) fn 範囲の泥を再ベイクする(
        &self, 範囲: &チャンクの格子点の範囲, 材質: 世界の材質の格子, 前の被覆: &道路の泥の被覆
    ) -> (世界の材質の格子, (道路の泥の被覆, 泥の焼き直しの前)) {
        let 矩形 = 格子点の矩形::範囲の矩形(範囲);
        let mut 重みlist = 材質.矩形の重みを切り出す(&矩形);
        for 覆った in 前の被覆.覆った格子点list() {
            let 番号 = usize::try_from(覆った.範囲の中の番号()).unwrap_or_else(|_| panic!("範囲の中の番号が usize に収まるという不変条件が破られた"));
            *重みlist.get_mut(番号).unwrap_or_else(|| panic!("泥の被覆の番号{番号}が範囲の格子点の数より小さいという前提が破られた")) = 覆った.覆う前の重み();
        }
        let 泥の範囲list: Vec<_> = self.道路list().iter().filter_map(|道路| 道路.calc道路の泥の範囲()).collect();
        let 位置 = 範囲の格子点の位置::from範囲(範囲);
        let mut 覆った格子点list = Vec::new();
        for (番号, 重み) in 位置.iter番号().zip(重みlist.iter_mut()) {
            let 格子点の位置 = 位置.番号の位置(番号);
            if 泥の範囲list.iter().any(|泥の範囲| 泥の範囲.下にあるか(格子点の位置)) {
                覆った格子点list.push(覆った格子点::new(番号, *重み));
                *重み = 層の重み::泥だけの重み();
            }
        }
        let 前 = 泥の焼き直しの前::new(材質の前の重み::from格子の矩形(&材質, 矩形.clone()), 前の被覆.clone());
        (材質.矩形へ重みを書き戻した格子を返す(&矩形, &重みlist), (道路の泥の被覆::from覆った格子点list(覆った格子点list), 前))
    }
}
