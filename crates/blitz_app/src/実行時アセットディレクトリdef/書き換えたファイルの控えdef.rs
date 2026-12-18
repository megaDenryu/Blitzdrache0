//! @explain @contract 書き換えたファイル1つの場所と、書く前の中身と、書いた中身。担当するのは、今の中身が書いた中身のままのときだけ、書く前の中身へ戻すことである。
//!
//! 書いた中身と比べてから戻すのは、走行中に人や道具が同じファイルへ書いた内容を黙って消さないためである。書く前に無かったファイルは、書いた中身のままなら消して戻す。

use blitz_file::絶対ファイルパス;

use crate::error::起動Error;

pub(super) struct 書き換えたファイルの控え {
    場所: 絶対ファイルパス,
    書く前の中身: Option<Vec<u8>>, // 書く前にファイルが無ければ`None`
    書いた中身: Vec<u8>,
}

pub(super) enum 書き換えを戻した結果Kind {
    戻し済み,
    変更競合のため未復元,
}

impl 書き換えたファイルの控え {
    pub(super) fn from場所と中身(場所: 絶対ファイルパス, 書く前の中身: Option<Vec<u8>>, 書いた中身: Vec<u8>) -> Self {
        Self { 場所, 書く前の中身, 書いた中身 }
    }

    pub(super) fn 場所(&self) -> &絶対ファイルパス {
        &self.場所
    }

    /// @contract @explain 今の中身が書いた中身のままのときだけ、書く前の中身へ戻す。今の中身が違うか、ファイルが無くなっていれば、何も書かずに戻さなかった結果を返す。
    pub(super) fn try_戻す(&self) -> Result<書き換えを戻した結果Kind, 起動Error> {
        if !self.場所.在るか() {
            return Ok(書き換えを戻した結果Kind::変更競合のため未復元);
        }
        let 今の中身 = self.場所.try_readバイト列().map_err(|エラー| self.to戻せなかった起動error(エラー))?;
        if 今の中身 != self.書いた中身 {
            return Ok(書き換えを戻した結果Kind::変更競合のため未復元);
        }
        let 書き戻した結果 = match &self.書く前の中身 {
            Some(中身) => self.場所.try_一時ファイル経由で書き込む(中身),
            None => self.場所.try_消す(),
        };
        書き戻した結果.map_err(|エラー| self.to戻せなかった起動error(エラー))?;
        Ok(書き換えを戻した結果Kind::戻し済み)
    }

    fn to戻せなかった起動error(&self, エラー: std::io::Error) -> 起動Error {
        起動Error::アセット書き換え失敗(format!("{}: 戻せなかった: {エラー}", self.場所))
    }
}
