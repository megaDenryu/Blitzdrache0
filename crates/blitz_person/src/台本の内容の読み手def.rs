//! @purpose @contract @see 台本の内容(共通ヘッダーの後ろ)を、境界の外へ進まずに読む位置。どんなバイト列でも panic しない。値の読み方の土台は内容の読み手が持つ。
//! 参照: `_doc/設計/アセット実行時形式.md`「台本の内容の版1」

use blitz_engine::バイト列の読み書きError;
use blitz_progress::{時間帯の名前, 時間帯の指定, 時間帯の番号, 章の名前, 章の番号, 章の番号の範囲, 進行の定義, 進行の条件};
use blitz_rpg_conversation::台詞の識別子;

use crate::内容の読み手def::内容の読み手;
use crate::台本の内容の書き手def::台本の内容の書き手;
use crate::{人物の台本, 人物の識別子, 台本, 台本のreadError, 台本の台詞の行, 台本の場面, 台本の話者};

pub(crate) struct 台本の内容の読み手<'内容> {
    読み手: 内容の読み手<'内容>,
}

impl<'内容> 台本の内容の読み手<'内容> {
    pub(crate) fn new(内容: &'内容 [u8]) -> Self {
        Self { 読み手: 内容の読み手::new(内容) }
    }

    // @explain 進行の定義・人物の件数・人物ごとの識別子と場面を、書き手が書いた順に読み、読み残しを断って台本を作る。
    pub(crate) fn try_read台本(mut self) -> Result<台本, 台本のreadError> {
        let 進行の定義 = self.try_read進行の定義()?;
        let 人物の件数 = self.読み手.try_read件数(台本の内容の書き手::人物1人の最小バイト数)?;
        let mut 人物の台本list = Vec::with_capacity(人物の件数);
        for _ in 0..人物の件数 {
            人物の台本list.push(self.try_read人物の台本()?);
        }
        self.読み手.check末尾まで読んだこと()?;
        Ok(台本::try_new(進行の定義, 人物の台本list)?)
    }

    fn try_read進行の定義(&mut self) -> Result<進行の定義, 台本のreadError> {
        let 章の件数 = self.読み手.try_read件数(台本の内容の書き手::名前の最小バイト数)?;
        let mut 章list = Vec::with_capacity(章の件数);
        for _ in 0..章の件数 {
            章list.push(章の名前::try_new(self.読み手.try_read文字列()?.to_owned())?);
        }
        let 時間帯の件数 = self.読み手.try_read件数(台本の内容の書き手::名前の最小バイト数)?;
        let mut 時間帯list = Vec::with_capacity(時間帯の件数);
        for _ in 0..時間帯の件数 {
            時間帯list.push(時間帯の名前::try_new(self.読み手.try_read文字列()?.to_owned())?);
        }
        Ok(進行の定義::try_new(章list, 時間帯list)?)
    }

    fn try_read人物の台本(&mut self) -> Result<人物の台本, 台本のreadError> {
        let 人物 = 人物の識別子::try_new(self.読み手.try_read文字列()?.to_owned())?;
        let 場面の件数 = self.読み手.try_read件数(台本の内容の書き手::場面1つの最小バイト数)?;
        let mut 場面list = Vec::with_capacity(場面の件数);
        for _ in 0..場面の件数 {
            場面list.push(self.try_read場面()?);
        }
        Ok(人物の台本::new(人物, 場面list))
    }

    // @explain 場面1つを、章の範囲の始まりと終わり・時間帯の指定・居場所・様子・会話・2回目の会話の順に読む。
    fn try_read場面(&mut self) -> Result<台本の場面, 台本のreadError> {
        let 始まり = self.try_read章の番号()?;
        let 終わり = self.try_read章の番号()?;
        let 章の範囲 = match (始まり, 終わり) {
            (None, None) => 章の番号の範囲::default(),
            (Some(始まり), None) => 章の番号の範囲::from始まり以降(始まり),
            (None, Some(終わり)) => 章の番号の範囲::from終わりまで(終わり),
            (Some(始まり), Some(終わり)) => 章の番号の範囲::try_from両端(始まり, 終わり)?,
        };
        let 時間帯 = self.try_read時間帯の指定()?;
        let 居場所 = self.try_read有無付きの文字列()?;
        let 様子 = self.try_read有無付きの文字列()?;
        let 会話 = self.try_read会話()?;
        let 二回目の会話 = Some(self.try_read会話()?).filter(|会話| !会話.is_empty());
        let 場面 = 台本の場面::new(進行の条件::new(章の範囲, 時間帯), 会話);
        let 場面 = 居場所.into_iter().fold(場面, 台本の場面::with居場所);
        let 場面 = 様子.into_iter().fold(場面, 台本の場面::with様子);
        Ok(二回目の会話.into_iter().fold(場面, 台本の場面::with二回目の会話))
    }

    // @explain 0は章の番号が無いことを、1以上は位置に1を足した値を表す。
    fn try_read章の番号(&mut self) -> Result<Option<章の番号>, 台本のreadError> {
        let 値 = self.読み手.try_read_u32()?;
        let Some(位置の値) = 値.checked_sub(1) else {
            return Ok(None);
        };
        Ok(Some(章の番号::from位置(usize::try_from(位置の値).map_err(|_| バイト列の読み書きError::長さ表現不能)?)))
    }

    // @explain 件数0はどの時間帯でもよい指定を表す。1以上なら、その件数の番号を読む。
    fn try_read時間帯の指定(&mut self) -> Result<時間帯の指定, 台本のreadError> {
        let 件数 = self.読み手.try_read件数(台本の内容の書き手::番号1つのバイト数)?;
        if 件数 == 0 {
            return Ok(時間帯の指定::どの時間帯でもよい());
        }
        let 先頭 = self.try_read時間帯の番号()?;
        let mut 残り = Vec::with_capacity(件数.saturating_sub(1));
        for _ in 1..件数 {
            残り.push(self.try_read時間帯の番号()?);
        }
        Ok(時間帯の指定::from番号list(先頭, 残り))
    }

    fn try_read時間帯の番号(&mut self) -> Result<時間帯の番号, 台本のreadError> {
        let 位置 = usize::try_from(self.読み手.try_read_u32()?).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
        Ok(時間帯の番号::from位置(位置))
    }

    fn try_read有無付きの文字列(&mut self) -> Result<Option<String>, 台本のreadError> {
        if !self.読み手.try_read有無()? {
            return Ok(None);
        }
        Ok(Some(self.読み手.try_read文字列()?.to_owned()))
    }

    fn try_read会話(&mut self) -> Result<Vec<台本の台詞の行>, 台本のreadError> {
        let 行の件数 = self.読み手.try_read件数(台本の内容の書き手::台詞の行1つの最小バイト数)?;
        let mut 行list = Vec::with_capacity(行の件数);
        for _ in 0..行の件数 {
            let 識別子 = 台詞の識別子::from導いた値(self.読み手.try_read_u64()?);
            let 話者 = self.読み手.try_read文字列()?.to_owned();
            let 文 = self.読み手.try_read文字列()?.to_owned();
            行list.push(台本の台詞の行::new(識別子, 台本の話者::new(話者), 文));
        }
        Ok(行list)
    }
}
