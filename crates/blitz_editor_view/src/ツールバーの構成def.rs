//! @explain @purpose @contract @see ツールバーの構成: ツールバーに置く操作登録表の行と、その左からの順。利用者が決める。1つの操作は1個までしか置けない(説明書「2.2 すべての機能とツールバー」)。
//!
//! 構成は、行を保存キーで指す。行の宣言は、エディターの操作の宣言List(組み込みの行と名乗りから作る行を合わせた並び)が持ち、行を読む操作は、その並びを引数で受ける。
//! 構成は、今のエディターが出さないものも、元の位置のまま持つ。再生を持たないエディターの再生の行、登録していない編集モードの行、今のエディターが知らない保存キー(別のバージョンのエディターが保存した行)である。出さないことと、保存した構成から消すことを分けるためである(説明書2.2)。同じ設定のファイルを、別のバージョンのビルドが読み書きすることがあり、知らない保存キーを捨てると、そのビルドで構成を変えただけで、利用者が固定したボタンを知らないうちに失う。
//! 出すかは `エディターの操作の宣言::すべての機能に出すか` が答え、全部の機能の一覧とツールバーを描く側と、左へ・右へ動かす変更が同じ判定を使う。
//! 保存するファイルの形式(バージョンと JSON)は層6が持ち、この型は保存キーlistとの変換だけを持つ。
//! 参照: `_doc/設計/エディターの操作の入口の実装の設計.md`「境目の契約」。
#[path = "ツールバーの構成def/ツールバーの構成の変更def.rs"]
mod ツールバーの構成の変更def;
#[path = "ツールバーの構成def/初めの構成.rs"]
mod 初めの構成;

use blitz_design::{MValueObject, M不変Data};

use crate::{エディターの操作の宣言, エディターの操作の宣言List, 保存キー, 画面から求めた操作};
pub use ツールバーの構成の変更def::ツールバーの構成の変更;

/// @explain ツールバーの構成とは、ツールバーに置く操作登録表の行と今のエディターが知らない保存キーを、左から利用者が決めた順に、重ねずに並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ツールバーの構成 {
    項目list: Vec<ツールバーの項目>,
}
impl M不変Data for ツールバーの構成 {}
impl MValueObject for ツールバーの構成 {}

// @explain ツールバーの項目: 構成の1件。操作登録表の行(保存キーで指す)か、今のエディターが知らない保存キーである。
#[derive(Debug, Clone, PartialEq, Eq)]
enum ツールバーの項目 {
    行(保存キー),
    知らない保存キー(String),
}

impl ツールバーの構成 {
    /// @explain @see 初めて起動したときの構成。説明書2.2の表の順である。
    pub fn 初めの構成(宣言list: &エディターの操作の宣言List) -> Self {
        初めの構成::初めの構成の行(宣言list).into_iter().fold(Self { 項目list: Vec::new() }, |構成, 行| 構成.with末尾へ行を足した構成(行))
    }

    /// @explain @purpose 初めて起動したときに、ツールバーへ左から並べる操作。UI のカタログが、製品と同じ順の見本を並べるために読む。
    pub fn 初めの構成の操作list() -> impl Iterator<Item = 画面から求めた操作> {
        初めの構成::初めの構成の操作list()
    }

    /// @explain @contract 保存した保存キーlistから作る。宣言Listに無い保存キーも、知らない保存キーとして元の位置に持つ。同じ保存キーが2回あれば、後のほうを捨てる。空の構成は空のツールバーである。
    pub fn from保存キーlist<'キー>(宣言list: &エディターの操作の宣言List, 保存キーlist: impl IntoIterator<Item = &'キー str>) -> Self {
        let mut 構成 = Self { 項目list: Vec::new() };
        for 表記 in 保存キーlist {
            if 構成.iter保存キー().any(|置いた| 置いた == 表記) {
                continue;
            }
            match 宣言list.find保存キーの表記の行(表記) {
                Some(行) => 構成.項目list.push(ツールバーの項目::行(行.保存キー())),
                None => 構成.項目list.push(ツールバーの項目::知らない保存キー(表記.to_string())),
            }
        }
        構成
    }

    /// @explain @contract 左から並べた、ツールバーに置く操作登録表の行。知らない保存キーは含まない。出すかは描く側が `エディターの操作の宣言::すべての機能に出すか` で決める。
    pub fn iter行<'a>(&'a self, 宣言list: &'a エディターの操作の宣言List) -> impl Iterator<Item = &'a エディターの操作の宣言> {
        self.項目list.iter().filter_map(|項目| match 項目 {
            ツールバーの項目::行(キー) => 宣言list.find保存キーの行(*キー),
            ツールバーの項目::知らない保存キー(_) => None,
        })
    }

    /// @explain 左から並べた保存キー。知らない保存キーも元の位置に含む。保存するファイルへ書く。
    pub fn iter保存キー(&self) -> impl Iterator<Item = &str> + '_ {
        self.項目list.iter().map(|項目| match 項目 {
            ツールバーの項目::行(キー) => キー.表記(),
            ツールバーの項目::知らない保存キー(キー) => キー.as_str(),
        })
    }

    /// @explain 今のエディターが知らない保存キー。層6がログへ書く。
    pub fn iter知らない保存キー(&self) -> impl Iterator<Item = &str> + '_ {
        self.項目list.iter().filter_map(|項目| match 項目 {
            ツールバーの項目::行(_) => None,
            ツールバーの項目::知らない保存キー(キー) => Some(キー.as_str()),
        })
    }

    pub fn 置いているか(&self, 行: &エディターの操作の宣言) -> bool {
        self.find位置(行.保存キー()).is_some()
    }

    /// @explain @contract 変更を適用した構成を返す。固定するのが宣言Listに無い操作か、もう置いている操作なら、変えない。外すのが置いていない操作なら、変えない。
    /// 左へ・右へは、出している行(`出すか` が真の行)どうしで入れ替え、あいだの出していない項目は元の順のまま残す。動かす行を出していないとき、出している隣が無いときは、変えない。
    #[must_use]
    pub fn apply変更(&self, 宣言list: &エディターの操作の宣言List, 変更: ツールバーの構成の変更, 出すか: impl Fn(&エディターの操作の宣言) -> bool) -> Self {
        let 構成 = self.clone();
        match 変更 {
            ツールバーの構成の変更::固定する(操作) => match 宣言list.find操作の行(操作) {
                Some(行) => 構成.with末尾へ行を足した構成(行),
                None => 構成,
            },
            ツールバーの構成の変更::外す(操作) => match 宣言list.find操作の行(操作) {
                Some(行) => Self {
                    項目list: 構成.項目list.into_iter().filter(|項目| *項目 != ツールバーの項目::行(行.保存キー())).collect(),
                },
                None => 構成,
            },
            ツールバーの構成の変更::左へ動かす(操作) => 構成.with出している隣と入れ替えた構成(宣言list, 操作, &出すか, 移す向き::左),
            ツールバーの構成の変更::右へ動かす(操作) => 構成.with出している隣と入れ替えた構成(宣言list, 操作, &出すか, 移す向き::右),
        }
    }

    // @explain @contract 動かす行を、出している隣の行の向こう側へ移した構成。動かす行が無いか出していないか、出している隣が無ければ、変えない。
    #[must_use]
    fn with出している隣と入れ替えた構成(mut self, 宣言list: &エディターの操作の宣言List, 操作: 画面から求めた操作, 出すか: &impl Fn(&エディターの操作の宣言) -> bool, 向き: 移す向き) -> Self {
        let 出しているか = |項目: &ツールバーの項目| matches!(項目, ツールバーの項目::行(キー) if 宣言list.find保存キーの行(*キー).is_some_and(出すか));
        let Some(位置) = 宣言list.find操作の行(操作).and_then(|行| self.find位置(行.保存キー())).filter(|位置| 出しているか(&self.項目list[*位置])) else {
            return self;
        };
        let 隣 = match 向き {
            移す向き::左 => (0..位置).rev().find(|候補| 出しているか(&self.項目list[*候補])),
            移す向き::右 => (位置 + 1..self.項目list.len()).find(|候補| 出しているか(&self.項目list[*候補])),
        };
        if let Some(隣) = 隣 {
            let 項目 = self.項目list.remove(位置);
            self.項目list.insert(隣, 項目);
        }
        self
    }

    // @explain まだ置いていなければ、末尾へ足した構成。
    #[must_use]
    fn with末尾へ行を足した構成(mut self, 行: &エディターの操作の宣言) -> Self {
        if !self.置いているか(行) {
            self.項目list.push(ツールバーの項目::行(行.保存キー()));
        }
        self
    }

    fn find位置(&self, キー: 保存キー) -> Option<usize> {
        self.項目list.iter().position(|項目| *項目 == ツールバーの項目::行(キー))
    }
}

// @explain 移す向き: 動かす行の、左の隣か右の隣か。
#[derive(Clone, Copy)]
enum 移す向き {
    左,
    右,
}
