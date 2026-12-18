//! @explain @coupled @see 章の本文。読む順に並ぶブロックの列であり、ブロックの中身を替える・分割する・前と結合する・除く・場面区切りを入れる・場面区切りを消す操作を持つ。
//! どの操作も、新しい本文か、替えられない理由を返す。位置は本文の中のブロックの位置であり、本文の外へ出さない。
//! 注意: 新しく作るブロックの識別子が物語帳の中で重ならないことは、この型では確認しない。`章List` が、章を書き換える書き換えを作るときに確認する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md` の「コマンド」。

#[path = "本文def/ブロックの位置def.rs"]
mod ブロックの位置def;

use blitz_design::{MValueObject, M不変Data};
use ブロックの位置def::ブロックの位置;

use crate::{ブロック, ブロックの中身, ブロック識別子, 場面区切りの新しいブロック, 文, 文の中の位置, 新しいブロック識別子, 物語帳のコマンドの確認Error, 登場人物識別子, 章識別子};

/// @explain 本文とは、章のブロックを読む順に並べたもののことである。ブロックを1つも持たないこともある。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 本文 {
    ブロックlist: Vec<ブロック>,
}

impl M不変Data for 本文 {}
impl MValueObject for 本文 {}

impl 本文 {
    /// @explain @coupled 読む順に並べたブロックから本文を作る。ブロックの識別子が帳の中で重ならないことは物語帳が確認する。
    pub fn new(ブロックlist: Vec<ブロック>) -> Self {
        Self { ブロックlist }
    }

    /// @explain 本文のブロック。読む順に並ぶ。
    pub fn ブロックlist(&self) -> &[ブロック] {
        &self.ブロックlist
    }

    pub fn findブロック(&self, 識別子: &ブロック識別子) -> Option<&ブロック> {
        self.ブロックlist.iter().find(|ブロック| ブロック.識別子() == 識別子)
    }

    // @explain @contract 名指したブロックの文を替えた本文。台詞の話者は保つ。場面区切りは断る。
    pub(crate) fn try_withブロックの文(&self, 識別子: &ブロック識別子, 新しい文: 文) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 位置 = self.try_findブロックの位置(識別子)?;
        Ok(self.withブロックを置き換えた(位置, self.ブロックlist[位置.添字()].try_with文(新しい文)?))
    }

    // @explain @contract 名指した台詞の話者を替えた本文。文は保つ。台詞でないブロックは断る。
    pub(crate) fn try_withブロックの話者(&self, 識別子: &ブロック識別子, 新しい話者: Option<登場人物識別子>) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 位置 = self.try_findブロックの位置(識別子)?;
        Ok(self.withブロックを置き換えた(位置, self.ブロックlist[位置.添字()].try_with話者(新しい話者)?))
    }

    // @explain @contract 名指したブロックの種類を切り替えた本文。地の文は話者を決めていない台詞へ、台詞は地の文へ変わる。場面区切りは断る。
    pub(crate) fn try_withブロックの種類の切り替え(&self, 識別子: &ブロック識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 位置 = self.try_findブロックの位置(識別子)?;
        Ok(self.withブロックを置き換えた(位置, self.ブロックlist[位置.添字()].try_with種類の切り替え()?))
    }

    // @explain 名指したブロックを文の位置で2つに割り、後半を同じ種類の新しいブロックとして直後へ入れた本文。
    pub(crate) fn try_withブロックの分割(&self, 識別子: &ブロック識別子, 位置: 文の中の位置, 新しいブロック: 新しいブロック識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 添字 = self.try_findブロックの位置(識別子)?;
        let (前半, 後半) = self.ブロックlist[添字.添字()].try_分割(位置, 新しいブロック)?;
        Ok(self.withブロックを置き換えた(添字, 前半).withブロックを挿した(添字.次(), 後半))
    }

    // @explain @contract 名指したブロックを前と結合した本文。直前が場面区切りなら場面区切りだけを消し、直前が文を持つブロックなら直前の文の後ろへ自分の文を継ぎ足して自分を消す(直前の種類と話者を保つ)。章の先頭のブロックと、自分が場面区切りのものは断る。章は、断る理由の文に書く持ち主の章である。
    pub(crate) fn try_withブロックの前との結合(&self, 章: &章識別子, 識別子: &ブロック識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 位置 = self.try_findブロックの位置(識別子)?;
        let 自分の文 = self.ブロックlist[位置.添字()].try_文()?;
        let 前の位置 = 位置.前().ok_or_else(|| 物語帳のコマンドの確認Error::章の先頭のブロックは前と結合できない {
            章: 章.clone(), ブロック: 識別子.clone()
        })?;
        let 前のブロック = &self.ブロックlist[前の位置.添字()];
        match 前のブロック.中身().with末尾へ継ぎ足した文(自分の文) {
            Some(結合した中身) => Ok(self.withブロックを置き換えた(前の位置, ブロック::new(前のブロック.識別子().clone(), 結合した中身)).withブロックを除いた(位置)),
            None => Ok(self.withブロックを除いた(前の位置)),
        }
    }

    // @explain @contract 名指したブロックを除いた本文。ブロックが尽きたときだけ、補充のブロックの識別子で空の地の文を1つ入れる。補充を使うときに、補充の識別子が除くブロックの識別子と同じなら断る(除く前の帳の中のブロックの識別子と重なるため)。
    pub(crate) fn try_withブロックの除去(&self, 識別子: &ブロック識別子, 補充のブロック: 新しいブロック識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 除いた本文 = self.withブロックを除いた(self.try_findブロックの位置(識別子)?);
        if !除いた本文.ブロックlist.is_empty() {
            return Ok(除いた本文);
        }
        if 補充のブロック.識別子() == 識別子 {
            return Err(物語帳のコマンドの確認Error::新しいブロック識別子が重複 { 識別子: 識別子.clone() });
        }
        Ok(除いた本文.withブロックを挿した(ブロックの位置::new(0), ブロック::from識別子の空の地の文(補充のブロック.into識別子())))
    }

    // @explain @contract 直前のブロックの直後(無ければ本文の末尾)へ、場面区切りと空の地の文の2つを入れた本文。直前のブロックがこの本文に無ければ断る。章は、断る理由の文に書く持ち主の章である。
    pub(crate) fn try_with場面区切りの挿入(
        &self, 章: &章識別子, 直前のブロック: Option<&ブロック識別子>, 新しいブロック: &場面区切りの新しいブロック
    ) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 挿す位置 = match 直前のブロック {
            Some(直前) => self.try_findブロックの位置(直前).map(ブロックの位置::次).map_err(|_| 物語帳のコマンドの確認Error::直前のブロックが章に無い {
                章: 章.clone(), ブロック: 直前.clone()
            })?,
            None => ブロックの位置::new(self.ブロックlist.len()),
        };
        Ok(self.withブロックを挿した(挿す位置, 新しいブロック.続きの地の文のブロック()).withブロックを挿した(挿す位置, 新しいブロック.区切りのブロック()))
    }

    // @explain @contract 名指した場面区切りを除いた本文。場面区切りでないブロックは断る。
    pub(crate) fn try_with場面区切りの除去(&self, 識別子: &ブロック識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 位置 = self.try_findブロックの位置(識別子)?;
        if !matches!(self.ブロックlist[位置.添字()].中身(), ブロックの中身::場面区切り) {
            return Err(物語帳のコマンドの確認Error::場面区切りでないブロック { ブロック: 識別子.clone() });
        }
        Ok(self.withブロックを除いた(位置))
    }

    // @explain 識別子が合うブロックの位置。無ければブロックが無い失敗にする。
    fn try_findブロックの位置(&self, 識別子: &ブロック識別子) -> Result<ブロックの位置, 物語帳のコマンドの確認Error> {
        let 添字 = self.ブロックlist.iter().position(|ブロック| ブロック.識別子() == 識別子);
        添字.map(ブロックの位置::new).ok_or_else(|| 物語帳のコマンドの確認Error::ブロックが無い { ブロック: 識別子.clone() })
    }

    // @explain @contract 位置のブロックだけを替えた本文。前提: 位置は、この本文を探して得た位置である。
    #[must_use]
    fn withブロックを置き換えた(&self, 位置: ブロックの位置, 新しいブロック: ブロック) -> Self {
        let mut ブロックlist = self.ブロックlist.clone();
        ブロックlist[位置.添字()] = 新しいブロック;
        Self::new(ブロックlist)
    }

    // @explain @contract 位置へブロックを挿した本文。位置にあったブロックと、それより後ろのブロックは、1つ後ろへずれる。前提: 位置は本文のブロックの数以下である。
    #[must_use]
    fn withブロックを挿した(&self, 位置: ブロックの位置, 新しいブロック: ブロック) -> Self {
        let mut ブロックlist = self.ブロックlist.clone();
        ブロックlist.insert(位置.添字(), 新しいブロック);
        Self::new(ブロックlist)
    }

    // @explain @contract 位置のブロックを除いた本文。前提: 位置は、この本文を探して得た位置である。
    #[must_use]
    fn withブロックを除いた(&self, 位置: ブロックの位置) -> Self {
        let mut ブロックlist = self.ブロックlist.clone();
        ブロックlist.remove(位置.添字());
        Self::new(ブロックlist)
    }
}
