//! 開いた順の編集ファイルを持ち、基準の照合と追加と閉じる操作を担当する入れ物。
use crate::型を消した編集ファイルdef::型を消した編集ファイル;
use crate::{基準, 未保存の変更の扱い, 自動保存の失敗, 要求の処理Error, 起動の印, 閉じる要求};

#[derive(Default)]
pub(crate) struct 編集ファイルの並び {
    ファイルlist: Vec<Box<dyn 型を消した編集ファイル>>,
}
impl 編集ファイルの並び {
    pub(crate) fn 開いている数(&self) -> usize {
        self.ファイルlist.len()
    }
    pub(crate) fn iter編集ファイル(&self) -> impl Iterator<Item = &(dyn 型を消した編集ファイル + 'static)> {
        self.ファイルlist.iter().map(|ファイル| ファイル.as_ref())
    }
    pub(crate) fn iter編集ファイルmut(&mut self) -> impl Iterator<Item = &mut (dyn 型を消した編集ファイル + 'static)> {
        self.ファイルlist.iter_mut().map(|ファイル| ファイル.as_mut())
    }
    pub(crate) fn try_find照合mut(&mut self, 基準: &基準, 起動の印: &起動の印) -> Result<&mut (dyn 型を消した編集ファイル + 'static), 要求の処理Error> {
        let 位置 = self.try_find照合した位置(基準, 起動の印)?;
        Ok(self.ファイルlist[位置].as_mut())
    }
    fn try_find照合した位置(&self, 基準: &基準, 起動の印: &起動の印) -> Result<usize, 要求の処理Error> {
        if 基準.起動の印() != 起動の印 {
            return Err(要求の処理Error::起動の印が違う);
        }
        let 位置 = self
            .ファイルlist
            .iter()
            .position(|ファイル| ファイル.識別子() == 基準.識別子())
            .ok_or(要求の処理Error::編集ファイルが無い { 識別子: 基準.識別子() })?;
        let ファイル = &self.ファイルlist[位置];
        if ファイル.版() != 基準.版() {
            return Err(要求の処理Error::版が違う { 今の版: ファイル.版() });
        }
        Ok(位置)
    }
    pub(crate) fn try_閉じる(&mut self, 要求: &閉じる要求, 起動の印: &起動の印) -> Result<Option<自動保存の失敗>, 要求の処理Error> {
        let 位置 = self.try_find照合した位置(要求.基準(), 起動の印)?;
        if !self.ファイルlist[位置].保存済みか() && 要求.未保存の変更の扱い() == 未保存の変更の扱い::未保存なら断る {
            return Err(要求の処理Error::保存していない変更がある);
        }
        Ok(self.ファイルlist.remove(位置).自動保存を捨てる())
    }
    pub(crate) fn 足す(&mut self, ファイル: Box<dyn 型を消した編集ファイル>) -> &(dyn 型を消した編集ファイル + 'static) {
        let 位置 = self.ファイルlist.len();
        self.ファイルlist.push(ファイル);
        self.ファイルlist[位置].as_ref()
    }
}
