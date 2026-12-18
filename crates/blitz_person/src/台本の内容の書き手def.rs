//! @explain @see 台本の内容(共通ヘッダーの後ろ)を決まった順で書く入れ物。値の書き方の土台は内容の書き手が持つ。
//! 参照: `_doc/設計/アセット実行時形式.md`「台本の内容の版1」

use blitz_engine::バイト列の読み書きError;
use blitz_progress::{時間帯の指定, 章の番号, 進行の定義};
use blitz_rpg_conversation::会話の場面の判定対象;

use crate::内容の書き手def::内容の書き手;
use crate::{人物の識別子, 台本, 台本の台詞の行, 台本の場面};

pub(crate) struct 台本の内容の書き手 {
    書き手: 内容の書き手,
}

impl 台本の内容の書き手 {
    // @contract @purpose @explain 件数の後ろに続く1件が最も短いときのバイト数。この書き手が書く項目の順で数えた最小の長さであり、並べ方を変えたら、この5つも合わせる。読み手が件数の検査に使う。
    // 名前は長さ4バイトと1バイト以上の文字、人物は識別子と場面の件数、場面は章の2つの端と時間帯の件数と有無2つと会話2つの件数、台詞の行は識別子8バイトと文字列2つの長さである。
    pub(crate) const 名前の最小バイト数: usize = 5;
    pub(crate) const 人物1人の最小バイト数: usize = 9;
    pub(crate) const 場面1つの最小バイト数: usize = 22;
    pub(crate) const 台詞の行1つの最小バイト数: usize = 16;
    pub(crate) const 番号1つのバイト数: usize = 4;

    pub(crate) fn new() -> Self {
        Self { 書き手: 内容の書き手::new() }
    }

    // @explain @contract 進行の定義(章の名前のList・時間帯の名前のList)、人物の件数、人物ごとの識別子と場面のListの順に書く。人物は識別子の昇順である。
    pub(crate) fn try_write台本(mut self, 台本: &台本) -> Result<Vec<u8>, バイト列の読み書きError> {
        self.try_write進行の定義(台本.進行の定義())?;
        self.書き手.try_write件数(台本.iter人物の識別子().count())?;
        for 人物 in 台本.iter人物の識別子() {
            self.try_write人物の場面(台本, 人物)?;
        }
        Ok(self.書き手.intoバイト列())
    }

    fn try_write進行の定義(&mut self, 定義: &進行の定義) -> Result<(), バイト列の読み書きError> {
        self.書き手.try_write件数(定義.章list().len())?;
        for 章 in 定義.章list() {
            self.書き手.try_write文字列(章.文字列())?;
        }
        self.書き手.try_write件数(定義.時間帯list().len())?;
        for 時間帯 in 定義.時間帯list() {
            self.書き手.try_write文字列(時間帯.文字列())?;
        }
        Ok(())
    }

    fn try_write人物の場面(&mut self, 台本: &台本, 人物: &人物の識別子) -> Result<(), バイト列の読み書きError> {
        self.書き手.try_write文字列(人物.文字列())?;
        let 場面list = 台本.場面list(人物).unwrap_or_default();
        self.書き手.try_write件数(場面list.len())?;
        for 場面 in 場面list {
            self.try_write場面(場面)?;
        }
        Ok(())
    }

    // @explain 場面1つは、章の範囲の始まりと終わり・時間帯の指定・居場所・様子・会話・2回目の会話の順に書く。
    fn try_write場面(&mut self, 場面: &台本の場面) -> Result<(), バイト列の読み書きError> {
        self.try_write章の番号(場面.進行の条件().章().始まり())?;
        self.try_write章の番号(場面.進行の条件().章().終わり())?;
        self.try_write時間帯の指定(場面.進行の条件().時間帯())?;
        self.try_write有無付きの文字列(場面.居場所())?;
        self.try_write有無付きの文字列(場面.様子())?;
        let mut 話す順の会話 = 場面.iter話す順の会話();
        self.try_write会話(話す順の会話.next().unwrap_or_default())?;
        self.try_write会話(話す順の会話.next().unwrap_or_default())
    }

    // @explain 章の番号は、無ければ0、あれば位置に1を足した値で書く。
    fn try_write章の番号(&mut self, 章: Option<章の番号>) -> Result<(), バイト列の読み書きError> {
        self.書き手.try_write_u32(章.map_or(0, |章| 章.位置().saturating_add(1)))
    }

    // @explain 時間帯の指定は、どの時間帯でもよければ件数0、そうでなければ番号の件数と、昇順の番号で書く。
    fn try_write時間帯の指定(&mut self, 指定: &時間帯の指定) -> Result<(), バイト列の読み書きError> {
        let 番号set = 指定.番号set();
        self.書き手.try_write件数(番号set.map_or(0, |番号set| 番号set.len()))?;
        for 番号 in 番号set.into_iter().flatten() {
            self.書き手.try_write_u32(番号.位置())?;
        }
        Ok(())
    }

    fn try_write有無付きの文字列(&mut self, 文字列: Option<&str>) -> Result<(), バイト列の読み書きError> {
        self.書き手.write有無(文字列.is_some());
        match 文字列 {
            Some(文字列) => self.書き手.try_write文字列(文字列),
            None => Ok(()),
        }
    }

    fn try_write会話(&mut self, 行list: &[台本の台詞の行]) -> Result<(), バイト列の読み書きError> {
        self.書き手.try_write件数(行list.len())?;
        for 行 in 行list {
            self.書き手.write_u64(行.台詞の識別子().値());
            self.書き手.try_write文字列(行.話者())?;
            self.書き手.try_write文字列(行.文())?;
        }
        Ok(())
    }
}
