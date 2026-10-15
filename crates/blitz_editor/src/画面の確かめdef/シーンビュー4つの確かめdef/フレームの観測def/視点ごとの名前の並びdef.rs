//! 視点ごとのパスの名前の観測結果: シーンビュー4つのフレームの観測結果が、レンダラーの視点ごとに区切ったパスの名前を、エディターの中で組める値へ写して持つ型。並びの判定は兄弟の計算 `パスの並びの判定` と `完全な描き方の視点の比べ` がこの型のメソッドとして持つ。
//!
//! レンダラーの値をそのまま持たないのは、レンダラーの値はレンダラーの中でしか組めず、GPU を使わない試験が判定を確かめられないためである。
//! 置いた順の位置とパスの置き場は、どちらも描画入力とパスの名前の並びの中の位置であり、取り違えないよう別の型にする。置き場の番号の数え方(共有の前段が0番、描いた順の視点が1番から)はこのファイルの `パスの置き場` だけが持つ。

use blitz_design::{MValueObject, M不変Data, M観測結果};

/// 置いた順の位置とは、シーンビューを置いた描画入力の中の位置(0起点)のことである。レンダラーの視点の入力の順番と、フレームの描画の報告の視点ごとの並びの添字と同じ数であり、視点ごとのパスの名前とシーンビューを結ぶ鍵である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 置いた順の位置(usize);

impl M不変Data for 置いた順の位置 {}
impl MValueObject for 置いた順の位置 {}

impl 置いた順の位置 {
    pub(crate) fn new(位置: usize) -> Self {
        Self(位置)
    }
}

/// パスの置き場とは、1フレームのパスの名前を積んだ場所の番号のことである。全視点で共有する前段を0番、描いた順の視点を1番から数える。1フレームに1回のパスがどの置き場に積まれたかを数えるために使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct パスの置き場(usize);

impl M不変Data for パスの置き場 {}
impl MValueObject for パスの置き場 {}

impl パスの置き場 {
    /// 全視点で共有する前段の置き場。
    pub(crate) fn 共有の前段() -> Self {
        Self(0)
    }

    /// 描いた順の添字(0起点)の視点の置き場。
    pub(crate) fn from描いた順の添字(添字: usize) -> Self {
        Self(添字 + 1)
    }
}

/// 置き場に積んだ名前とは、パスの置き場と、そこに積んだパスの名前を積んだ順に並べた値の組のことである。観測結果の並びを借りて指す一時の値であり、参照を持つため、参照を持たないことを求める `M不変Data` とその下のマーカーを付けない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 置き場に積んだ名前<'並び> {
    置き場: パスの置き場,
    名前: &'並び [&'static str],
}

impl 置き場に積んだ名前<'_> {
    pub(crate) fn 置き場(&self) -> パスの置き場 {
        self.置き場
    }

    pub(crate) fn 名前(&self) -> &[&'static str] {
        self.名前
    }
}

/// 描いた視点の名前とは、1つの視点が積んだパスの名前を積んだ順に並べた値と、その視点を置いた順の位置の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 描いた視点の名前 {
    置いた順の位置: 置いた順の位置,
    名前: Vec<&'static str>,
}

impl M不変Data for 描いた視点の名前 {}
impl MValueObject for 描いた視点の名前 {}

impl 描いた視点の名前 {
    pub(crate) fn new(位置: 置いた順の位置, 名前: Vec<&'static str>) -> Self {
        Self { 置いた順の位置: 位置, 名前 }
    }

    pub(crate) fn 置いた順の位置(&self) -> 置いた順の位置 {
        self.置いた順の位置
    }

    pub(crate) fn 名前(&self) -> &[&'static str] {
        &self.名前
    }
}

/// 視点ごとのパスの名前の観測結果とは、1フレームのパスの名前を、全視点で共有する前段の名前の並びと、描いた順の視点ごとの名前の並びに区切った値のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 視点ごとのパスの名前の観測結果 {
    共有の前段: Vec<&'static str>,
    描いた順: Vec<描いた視点の名前>,
}

impl M不変Data for 視点ごとのパスの名前の観測結果 {}
impl M観測結果 for 視点ごとのパスの名前の観測結果 {}

impl 視点ごとのパスの名前の観測結果 {
    pub(crate) fn new(共有の前段: Vec<&'static str>, 描いた順: Vec<描いた視点の名前>) -> Self {
        Self { 共有の前段, 描いた順 }
    }

    /// 描いた順の視点ごとの名前の並び。
    pub(crate) fn 描いた順(&self) -> &[描いた視点の名前] {
        &self.描いた順
    }

    /// 共有の前段と描いた順の視点が積んだパスの本数の合計。UI と読み戻しはどの並びにも入らないため数えない。
    pub(crate) fn calcパスの本数(&self) -> usize {
        self.共有の前段.len() + self.描いた順.iter().map(|視点| 視点.名前().len()).sum::<usize>()
    }

    /// 置き場ごとに積んだ名前。共有の前段の置き場から、描いた順の視点の置き場へ続ける。
    pub(crate) fn 置き場ごとの名前(&self) -> Vec<置き場に積んだ名前<'_>> {
        let 共有の前段 = 置き場に積んだ名前 {
            置き場: パスの置き場::共有の前段(),
            名前: &self.共有の前段,
        };
        let 視点ごと = self.描いた順.iter().enumerate().map(|(添字, 視点)| 置き場に積んだ名前 {
            置き場: パスの置き場::from描いた順の添字(添字),
            名前: 視点.名前(),
        });
        std::iter::once(共有の前段).chain(視点ごと).collect()
    }
}
