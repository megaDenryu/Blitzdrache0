//! @purpose @see 名簿の内容(共通ヘッダーの後ろ)の並べ方を書く入れ物。値の書き方の土台は内容の書き手が持つ。
//! 参照: `_doc/設計/アセット実行時形式.md`「人物の名簿内容の版1」

use blitz_engine::{チャンク一辺, バイト列の読み書きError};
use blitz_math::メートル;

use crate::内容の書き手def::内容の書き手;
use crate::置いた人物;

/// @explain 名簿の内容の書き手とは、名簿の内容のバイト列を、人物の件数・チャンクの一辺(人物が1人以上のときだけ)・人物ごとの値の順に書く入れ物のことである。
pub(crate) struct 名簿の内容の書き手 {
    書き手: 内容の書き手,
}

impl 名簿の内容の書き手 {
    // @contract @coupled 人物1人が最も短いときのバイト数。`try_write人物` が書く項目の順で合計した量である。識別子と名前が1バイトずつ(長さ4バイトを含め各5バイト)と、チャンクの番号2つと長さ2つ(各4バイト)である。並べ方を変えたら、この値も合わせる。読み手が件数の検査に使う。
    pub(crate) const 人物1人の最小バイト数: usize = 26;

    pub(crate) fn new() -> Self {
        Self { 書き手: 内容の書き手::new() }
    }

    // @explain 人物がいないときは件数0だけを書く。いるときは、件数・チャンクの一辺・人物ごとの値の順に書く。
    pub(crate) fn try_write名簿(mut self, 一辺と人物list: Option<(チャンク一辺, &[置いた人物])>) -> Result<Vec<u8>, バイト列の読み書きError> {
        let Some((一辺, 人物list)) = 一辺と人物list else {
            self.書き手.try_write件数(0)?;
            return Ok(self.書き手.intoバイト列());
        };
        self.書き手.try_write件数(人物list.len())?;
        self.書き手.write_f32(一辺.f32値());
        for 人物 in 人物list {
            self.try_write人物(人物)?;
        }
        Ok(self.書き手.intoバイト列())
    }

    // @explain 人物1人は、識別子・名前・チャンクの番号(東西・南北)・チャンクの中の東と南の長さの順に書く。
    fn try_write人物(&mut self, 人物: &置いた人物) -> Result<(), バイト列の読み書きError> {
        self.書き手.try_write文字列(人物.識別子().文字列())?;
        self.書き手.try_write文字列(人物.名前().文字列())?;
        self.書き手.write_i32(人物.置いた位置().チャンク().x());
        self.書き手.write_i32(人物.置いた位置().チャンク().z());
        self.write長さ(人物.置いた位置().チャンクの中の位置().東へ測った長さ());
        self.write長さ(人物.置いた位置().チャンクの中の位置().南へ測った長さ());
        Ok(())
    }

    fn write長さ(&mut self, 長さ: メートル) {
        self.書き手.write_f32(長さ.値());
    }
}
