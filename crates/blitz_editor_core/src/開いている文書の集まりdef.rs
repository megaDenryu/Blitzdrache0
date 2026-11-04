//! 種類の違う開いている文書を、型を消して開いた順に並べ、識別子と保存先の実体で引ける入れ物。文書を開く係を1つ持ち、集まりの中の識別子は重ならない。
//! 同じ保存先かは、保存先の実体の表記で比べる。同じ実ファイルを、大文字と小文字の違い・短縮名・置き場の中のリンクを通した別の表記で2つ開かないためである。

use crate::型を消した文書の種類def::型を消した文書の種類;
use crate::実体の表記def::実体の表記;
use crate::文書を開く係def::文書を開く係;
use crate::{
    保存の内容, 型を消した文書, 文書の名前を付けて保存Error, 文書の追加Error, 確かめた新しい保存先, 置き場の下の保存先, 自動保存の使い方, 自動保存の失敗, 開いている編集ファイルの識別子
};

// 開いた順の型を消した文書と、文書を開く係の組。
pub(crate) struct 開いている文書の集まり {
    係: 文書を開く係,
    文書list: Vec<Box<dyn 型を消した文書>>,
}

impl 開いている文書の集まり {
    pub(crate) fn from係(係: 文書を開く係) -> Self {
        Self { 係, 文書list: Vec::new() }
    }

    pub(crate) fn 自動保存の使い方(&self) -> 自動保存の使い方 {
        self.係.自動保存の使い方()
    }

    pub(crate) fn 開いている数(&self) -> usize {
        self.文書list.len()
    }

    pub(crate) fn iter文書(&self) -> impl Iterator<Item = &(dyn 型を消した文書 + 'static)> {
        self.文書list.iter().map(|文書| 文書.as_ref())
    }

    pub(crate) fn iter文書mut(&mut self) -> impl Iterator<Item = &mut (dyn 型を消した文書 + 'static)> {
        self.文書list.iter_mut().map(|文書| 文書.as_mut())
    }

    pub(crate) fn find文書mut(&mut self, 識別子: 開いている編集ファイルの識別子) -> Option<&mut (dyn 型を消した文書 + 'static)> {
        self.iter文書mut().find(|文書| 文書.識別子() == 識別子)
    }

    // 保存先の実体の表記が同じ文書。
    pub(crate) fn find実体の文書(&self, 実体: &実体の表記) -> Option<&(dyn 型を消した文書 + 'static)> {
        self.iter文書().find(|文書| 文書.保存先().実体() == 実体)
    }

    // 保存先の実体が同じ文書を既に開いているときは断る。
    fn try_保存先を開いていないと確かめる(&self, 保存先: &置き場の下の保存先) -> Result<(), 文書の追加Error> {
        if self.find実体の文書(保存先.実体()).is_some() {
            return Err(文書の追加Error::保存先を既に開いている { 保存先: 保存先.相対パス().clone() });
        }
        Ok(())
    }

    // 新しい保存先へ文書を作ってよいかを確かめる。同じ実体の保存先を既に開いているときと、保存先にファイルがあるときは断る。
    fn try_新しい保存先を確かめる(&self, 保存先: &置き場の下の保存先) -> Result<(), 文書の追加Error> {
        self.try_保存先を開いていないと確かめる(保存先)?;
        if 保存先.保存先().ファイル().在るか() {
            return Err(文書の追加Error::保存先にファイルがある { 保存先: 保存先.相対パス().clone() });
        }
        Ok(())
    }

    pub(crate) fn try_新しい文書を作って足す(&mut self, 種類: &dyn 型を消した文書の種類, 保存先: 置き場の下の保存先) -> Result<&(dyn 型を消した文書 + 'static), 文書の追加Error> {
        self.try_新しい保存先を確かめる(&保存先)?;
        let 作った = 種類.新しい文書を作る(保存先, &mut self.係);
        Ok(self.足す(作った))
    }

    // 保存先のファイルを読んで文書として開いて足す。同じ実体の保存先を既に開いているときは、読まずに断る。
    pub(crate) fn try_文書を開いて足す(&mut self, 種類: &dyn 型を消した文書の種類, 保存先: 置き場の下の保存先) -> Result<&(dyn 型を消した文書 + 'static), 文書の追加Error> {
        self.try_保存先を開いていないと確かめる(&保存先)?;
        let 開いた = 種類.try_文書を開く(保存先, &mut self.係)?;
        Ok(self.足す(開いた))
    }

    // 自動保存のファイルの中身から文書を戻して足す。同じ実体の保存先を既に開いているときは、戻さずに断る。
    pub(crate) fn try_自動保存から戻して足す(&mut self, 種類: &dyn 型を消した文書の種類, 保存先: 置き場の下の保存先, 内容: &保存の内容) -> Result<(), 文書の追加Error> {
        self.try_保存先を開いていないと確かめる(&保存先)?;
        let 戻した = 種類.try_自動保存から戻す(保存先, 内容, &mut self.係)?;
        self.足す(戻した);
        Ok(())
    }

    // その識別子の文書を、新しい保存先へ名前を付けて保存する。同じ実体の保存先を開いている文書があるとき(保存する文書自身を含む)と、保存先にファイルがあるときは、書かずに断る。書けたなら、前の保存先の自動保存のファイルを消せなかったことを返す。
    pub(crate) fn try_名前を付けて保存する(&mut self, 識別子: 開いている編集ファイルの識別子, 保存先: 置き場の下の保存先) -> Result<Option<自動保存の失敗>, 文書の名前を付けて保存Error> {
        let 位置 = self.位置(識別子).ok_or(文書の名前を付けて保存Error::文書が無い { 識別子 })?;
        if self.find実体の文書(保存先.実体()).is_some() {
            return Err(文書の名前を付けて保存Error::保存先を既に開いている { 保存先: 保存先.相対パス().clone() });
        }
        if 保存先.保存先().ファイル().在るか() {
            return Err(文書の名前を付けて保存Error::保存先にファイルがある { 保存先: 保存先.相対パス().clone() });
        }
        self.文書list[位置].try_名前を付けて保存する(確かめた新しい保存先::from確かめた保存先(保存先)).map_err(文書の名前を付けて保存Error::保存できない)
    }

    // その識別子の文書を集まりから外し、この起動が持つ自動保存のファイルを消す。外したなら消せなかったことを、その識別子の文書が無ければ無いを返す。
    pub(crate) fn 閉じる(&mut self, 識別子: 開いている編集ファイルの識別子) -> Option<Option<自動保存の失敗>> {
        let 位置 = self.位置(識別子)?;
        Some(self.文書list.remove(位置).自動保存を捨てる())
    }

    // この起動が持つ自動保存のファイルを全部消す。消せなかったものを並べて返す。
    pub(crate) fn 自動保存を全部捨てる(&mut self) -> Vec<自動保存の失敗> {
        self.iter文書mut().filter_map(|文書| 文書.自動保存を捨てる()).collect()
    }

    fn 位置(&self, 識別子: 開いている編集ファイルの識別子) -> Option<usize> {
        self.文書list.iter().position(|文書| 文書.識別子() == 識別子)
    }

    fn 足す(&mut self, 文書: Box<dyn 型を消した文書>) -> &(dyn 型を消した文書 + 'static) {
        let 位置 = self.文書list.len();
        self.文書list.push(文書);
        self.文書list[位置].as_ref()
    }
}
