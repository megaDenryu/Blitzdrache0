//! @contract 配置情報と世界の木のゲームオブジェクトと世界のファイルと道路の点と等高線の線の選択は、更新メソッド `with〜` が、新しく選んでいるものを持っていれば、ほかの選択を外す。None を渡して呼ぶと、自分の選択だけを外し、ほかの選択を外さない(説明書「5.1 選んでいるもの」)。
//! @contract 配置情報と世界の木のゲームオブジェクトと世界のファイルの選択は世界の中の1つの物(世界のファイルは世界そのもの)を指すため、編集中のチャンクを替えても外さない。道路の点と等高線の線の選択は外す。
//! @contract フィールドを非公開にして別のモジュールに置くのは、チャンク編集のパネルのほかのメソッドがこの規則を通らずに部分のパネルを書き換えられないようにするためである。
//! @see `_doc/設計/ネイティブ版エディターの使い方.md`「5.1 選んでいるもの」、`_doc/設計/ネイティブ版エディター基盤.md`「判断21」。

use blitz_chunk_editing_core::{世界のファイル, 動物の識別子, 建物の識別子, 選んでいる配置情報};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::道具の識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

use super::選んでいる世界の物def::選んでいる世界の物;
use crate::建物と散布のパネル;
use crate::見下ろし図の編集::見下ろし図のパネル;
use crate::道路の編集::道路のパネル;

/// @explain @contract 選択対象パネルとは、選んでいる配置情報と、選んでいる世界の木のゲームオブジェクトと、世界のファイルを選んでいるかと、建物と散布のパネル・道路のパネル・見下ろし図のパネルの組であり、そのうち選んでいるものを持つのが多くとも1つであるもののことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 選択対象パネル {
    配置情報: Option<選んでいる配置情報>,
    世界の木のゲームオブジェクト: Option<ゲームオブジェクトの識別子>, // @contract 選んでいる世界のインスタンス。識別子は世界の中で重ならず、チャンクの境を越えても変わらない
    世界のファイルを選んでいるか: bool, // @rejected 構造のパネルの見出しで選んだ世界のファイルそのもの。値を持たない
    建物と散布: 建物と散布のパネル,
    道路: 道路のパネル,
    見下ろし図: 見下ろし図のパネル,
}

impl M不変Data for 選択対象パネル {}
impl MValueObject for 選択対象パネル {}

impl 選択対象パネル {
    pub fn 配置情報(&self) -> Option<&選んでいる配置情報> {
        self.配置情報.as_ref()
    }

    pub fn 世界の木のゲームオブジェクト(&self) -> Option<ゲームオブジェクトの識別子> {
        self.世界の木のゲームオブジェクト
    }

    pub fn 世界のファイルを選んでいるか(&self) -> bool {
        self.世界のファイルを選んでいるか
    }

    pub fn 選んでいる建物(&self) -> Option<&建物の識別子> {
        match &self.配置情報 {
            Some(選んでいる配置情報::建物(識別子)) => Some(識別子),
            Some(選んでいる配置情報::動物(_)) | None => None,
        }
    }

    pub fn 選んでいる動物(&self) -> Option<&動物の識別子> {
        match &self.配置情報 {
            Some(選んでいる配置情報::動物(識別子)) => Some(識別子),
            Some(選んでいる配置情報::建物(_)) | None => None,
        }
    }

    pub(super) fn 建物と散布(&self) -> &建物と散布のパネル {
        &self.建物と散布
    }

    pub fn 道路(&self) -> 道路のパネル {
        self.道路
    }

    pub fn 見下ろし図(&self) -> &見下ろし図のパネル {
        &self.見下ろし図
    }

    pub fn 等高線を描いている途中か(&self) -> bool {
        self.見下ろし図.描いている途中か()
    }

    pub fn 何かを選んでいるか(&self) -> bool {
        self.選んでいる道具().is_some()
    }

    pub fn 選んでいる物(&self) -> Option<選んでいる世界の物> {
        self.配置情報()
            .cloned()
            .map(選んでいる世界の物::配置情報)
            .or_else(|| self.道路.選んでいる点().map(選んでいる世界の物::道路の点))
            .or_else(|| self.見下ろし図.選んでいる線().map(選んでいる世界の物::等高線の線))
            .or_else(|| self.世界の木のゲームオブジェクト.map(選んでいる世界の物::世界の木のゲームオブジェクト))
            .or_else(|| self.世界のファイルを選んでいるか.then_some(選んでいる世界の物::世界のファイル))
    }

    pub fn 選んでいる道具(&self) -> Option<道具の識別子> {
        self.選んでいる物().map(|物| 物.道具の識別子())
    }

    /// @explain @contract @coupled 選んでいる配置情報か世界の木のゲームオブジェクトか世界のファイルが開いているファイルに無いか。コマンドの後(取り消しと消す操作を含む)に選びがまだあるかを確かめる1か所である。ファイルを開いていなければ、何を選んでいても無い扱いにする。どれも選んでいなければ偽である。
    pub fn 選択がファイルに無いか(&self, ファイル: Option<&世界のファイル>) -> bool {
        let 配置情報が無いか = self.配置情報().is_some_and(|選択| ファイル.is_none_or(|ファイル| !選択.世界のファイルにあるか(ファイル)));
        let 世界の木のゲームオブジェクトが無いか = self
            .世界の木のゲームオブジェクト
            .is_some_and(|識別子| ファイル.is_none_or(|ファイル| ファイル.世界の木().findチャンクとゲームオブジェクト(識別子).is_none()));
        let 世界のファイルが無いか = self.世界のファイルを選んでいるか && ファイル.is_none();
        配置情報が無いか || 世界の木のゲームオブジェクトが無いか || 世界のファイルが無いか
    }

    #[must_use]
    pub(super) fn with選んでいる配置情報(&self, 配置情報: Option<選んでいる配置情報>) -> Self {
        let 前 = if 配置情報.is_some() { self.選択を外した値() } else { self.clone() };
        Self { 配置情報, ..前 }
    }

    #[must_use]
    pub(super) fn with世界の木のゲームオブジェクト(&self, 識別子: Option<ゲームオブジェクトの識別子>) -> Self {
        let 前 = if 識別子.is_some() { self.選択を外した値() } else { self.clone() };
        Self {
            世界の木のゲームオブジェクト: 識別子, ..前
        }
    }

    #[must_use]
    pub(super) fn with世界のファイルの選択(&self) -> Self {
        Self {
            世界のファイルを選んでいるか: true,
            ..self.選択を外した値()
        }
    }

    #[must_use]
    pub(super) fn with建物と散布(&self, 建物と散布: 建物と散布のパネル) -> Self {
        Self { 建物と散布, ..self.clone() }
    }

    #[must_use]
    pub(super) fn with道路(&self, 道路: 道路のパネル) -> Self {
        let 前 = if 道路.選んでいる点().is_some() { self.選択を外した値() } else { self.clone() };
        Self { 道路, ..前 }
    }

    #[must_use]
    pub(super) fn with見下ろし図(&self, 見下ろし図: 見下ろし図のパネル) -> Self {
        let 前 = if 見下ろし図.選んでいる線().is_some() { self.選択を外した値() } else { self.clone() };
        Self { 見下ろし図, ..前 }
    }

    #[must_use]
    pub(super) fn 選択を外した値(&self) -> Self {
        Self {
            配置情報: None,
            世界の木のゲームオブジェクト: None,
            世界のファイルを選んでいるか: false,
            道路: self.道路.点の選択を外した値(),
            見下ろし図: self.見下ろし図.線の選択を外した値(),
            ..self.clone()
        }
    }

    #[must_use]
    pub(super) fn ファイルを開いた後の値(&self, ファイル: &世界のファイル) -> Self {
        Self {
            道路: self.道路.ファイルを開いた後の値(ファイル),
            見下ろし図: self.見下ろし図.ファイルを開いた後の値(),
            ..self.選択を外した値()
        }
    }

    /// @explain @contract @purpose @see 編集中のチャンクを替えた後の値。道路の点と等高線の線の選択を外し、描いている途中の等高線を捨てる。前のチャンクの線の番号を、新しいチャンクへ持ち越さないためである(説明書「4.11 編集するチャンクを替える」)。配置情報と世界の木のゲームオブジェクトと世界のファイルの選択は世界の中の1つの物を指すため外さない。
    #[must_use]
    pub(super) fn チャンクを替えた後の値(&self) -> Self {
        Self {
            配置情報: self.配置情報.clone(),
            世界の木のゲームオブジェクト: self.世界の木のゲームオブジェクト,
            世界のファイルを選んでいるか: self.世界のファイルを選んでいるか,
            見下ろし図: self.見下ろし図.線の選択を外した値().描いている途中の線を捨てた値(),
            ..self.選択を外した値()
        }
    }
}
