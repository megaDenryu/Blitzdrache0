//! パネルの番号: 開いているパネル1つを見分ける値と、パネルの種類。シーンビューは何枚でも開けるため番号で見分け、見下ろし図・インスペクター・棚は1つしか開けないため種類だけで見分ける(説明書「2.1 区画」)。
//! パネルの並べ方(`エディターのパネルの並べ方`)はこの値でパネルを指し、利用者ごとの設定へ並べ方と一緒に保存する。そのため serde で書いて読み戻せる。
//! パネルの種類は、操作中のパネル(キーとメニューの操作が効くパネル)になれるかの性質を持つ。なれるのはシーンビューと見下ろし図だけである(説明書「2.10 操作中のパネル」)。パネルの種類を足す実装者は、この列挙へ選択肢を1つ足し、なれるかと題名を答える。

use blitz_design::{MValueObject, M不変Data};

/// シーンビューの番号とは、開いているシーンビューを見分ける、0から数えた番号のことである。閉じたシーンビューの番号は、新しく開くシーンビューへ配り直してよい。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct シーンビューの番号 {
    番号: u32,
}

impl M不変Data for シーンビューの番号 {}
impl MValueObject for シーンビューの番号 {}

impl シーンビューの番号 {
    /// 初めて起動したときに開く、最初のシーンビューの番号。
    pub const 最初の: Self = Self { 番号: 0 };

    /// この番号の次の番号。
    #[must_use]
    pub const fn 次の番号(self) -> Self {
        Self { 番号: self.番号.saturating_add(1) }
    }

    /// 使っている番号のどれとも重ならない、いちばん小さい番号。
    pub fn find最初の空いた番号(使っている: &[Self]) -> Self {
        let mut 番号 = Self::最初の;
        while 使っている.contains(&番号) {
            番号 = 番号.次の番号();
        }
        番号
    }

    /// タブに出す題名。最初の番号は「シーンビュー」、ほかは1から数えた番号を添える(例「シーンビュー 2」)。
    pub fn 題名(self) -> String {
        match self.番号 {
            0 => "シーンビュー".to_string(),
            番号 => format!("シーンビュー {}", u64::from(番号) + 1),
        }
    }
}

/// パネルの種類とは、パネルがシーンビュー・見下ろし図・インスペクター・棚のどれかのことである。「表示」の「パネル」の行が、開くパネルをこの値で指す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum パネルの種類 {
    /// 三次元の地面を映すパネル。何枚でも開ける。
    シーンビュー,
    /// 編集中のチャンクを真上から見た二次元の図のパネル。
    見下ろし図,
    /// 選んでいるものの設定と、編集中のチャンクへ効く操作を縦に並べるパネル。
    インスペクター,
    /// 道具のカードを並べるパネル。
    棚,
}

impl M不変Data for パネルの種類 {}
impl MValueObject for パネルの種類 {}

impl パネルの種類 {
    /// 「表示」の「パネル」に並べる順の全部の種類。
    pub const 全部: [Self; 4] = [Self::シーンビュー, Self::見下ろし図, Self::インスペクター, Self::棚];

    /// メニューの行とタブに出す名前。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::シーンビュー => "シーンビュー",
            Self::見下ろし図 => "見下ろし図",
            Self::インスペクター => "インスペクター",
            Self::棚 => "棚",
        }
    }
}

/// パネルの番号とは、開いているパネルが、番号で見分けるシーンビューか、種類で見分ける見下ろし図・インスペクター・棚かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum パネルの番号 {
    /// 番号で見分けるシーンビュー。
    シーンビュー(シーンビューの番号),
    /// 見下ろし図。
    見下ろし図,
    /// インスペクター。
    インスペクター,
    /// 棚。
    棚,
}

impl M不変Data for パネルの番号 {}
impl MValueObject for パネルの番号 {}

impl パネルの番号 {
    /// このパネルの種類が、操作中のパネルになれるか。インスペクターと棚は、押しても操作中のパネルにならず、最後に押したパネルも変えない(説明書「2.5 キーが効くとき」「2.10 操作中のパネル」)。
    pub fn 操作中のパネルになれるか(self) -> bool {
        match self {
            Self::シーンビュー(_) | Self::見下ろし図 => true,
            Self::インスペクター | Self::棚 => false,
        }
    }

    /// シーンビューならその番号。ほかの種類なら無い。
    pub fn シーンビューの番号(self) -> Option<シーンビューの番号> {
        match self {
            Self::シーンビュー(番号) => Some(番号),
            Self::見下ろし図 | Self::インスペクター | Self::棚 => None,
        }
    }

    /// このパネルの種類。
    pub fn 種類(self) -> パネルの種類 {
        match self {
            Self::シーンビュー(_) => パネルの種類::シーンビュー,
            Self::見下ろし図 => パネルの種類::見下ろし図,
            Self::インスペクター => パネルの種類::インスペクター,
            Self::棚 => パネルの種類::棚,
        }
    }

    /// タブに出す題名。
    pub fn 題名(self) -> String {
        match self {
            Self::シーンビュー(番号) => 番号.題名(),
            Self::見下ろし図 | Self::インスペクター | Self::棚 => self.種類().表示名().to_string(),
        }
    }
}
