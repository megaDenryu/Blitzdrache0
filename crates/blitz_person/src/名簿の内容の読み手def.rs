//! 名簿の内容(共通ヘッダーの後ろ)の並べ方を、境界の外へ進まずに読む位置。どんなバイト列でも panic しない。値の読み方の土台は内容の読み手が持つ。
//! 参照: `_doc/設計/アセット実行時形式.md`「人物の名簿内容の版1」

use blitz_engine::{チャンク一辺, チャンク座標};
use blitz_math::メートル;

use crate::内容の読み手def::内容の読み手;
use crate::名簿の内容の書き手def::名簿の内容の書き手;
use crate::{チャンクの北西の角から測った単精度の位置, 人物の名前, 人物の識別子, 人物を置いた位置, 置いた人物, 置いた人物の名簿, 置いた人物の名簿のreadError};

/// 名簿の内容の読み手とは、名簿の内容のバイト列のうち、まだ読んでいない残りのことである。
pub(crate) struct 名簿の内容の読み手<'内容> {
    読み手: 内容の読み手<'内容>,
}

impl<'内容> 名簿の内容の読み手<'内容> {
    pub(crate) fn new(内容: &'内容 [u8]) -> Self {
        Self { 読み手: 内容の読み手::new(内容) }
    }

    // 人物の件数・チャンクの一辺(人物が1人以上のときだけ)・人物ごとの値を、書き手が書いた順に読み、読み残しを断って名簿を作る。
    pub(crate) fn try_read名簿(mut self) -> Result<置いた人物の名簿, 置いた人物の名簿のreadError> {
        let 人物の件数 = self.読み手.try_read件数(名簿の内容の書き手::人物1人の最小バイト数)?;
        if 人物の件数 == 0 {
            self.読み手.check末尾まで読んだこと()?;
            return Ok(置いた人物の名簿::人物のいない名簿());
        }
        let 一辺 = チャンク一辺::try_new(self.読み手.try_read_f32()?)?;
        let mut 人物list = Vec::with_capacity(人物の件数);
        for _ in 0..人物の件数 {
            人物list.push(self.try_read人物()?);
        }
        self.読み手.check末尾まで読んだこと()?;
        Ok(置いた人物の名簿::try_from一辺と人物list(一辺, 人物list)?)
    }

    // 人物1人を、書き手が書いた順に読む。
    fn try_read人物(&mut self) -> Result<置いた人物, 置いた人物の名簿のreadError> {
        let 識別子 = 人物の識別子::try_new(self.読み手.try_read文字列()?.to_owned())?;
        let 名前 = 人物の名前::try_new(self.読み手.try_read文字列()?.to_owned())?;
        let チャンク = チャンク座標::new(self.読み手.try_read_i32()?, self.読み手.try_read_i32()?);
        let チャンクの中の位置 = チャンクの北西の角から測った単精度の位置::try_from東と南へ測った長さ(self.try_read長さ()?, self.try_read長さ()?)?;
        Ok(置いた人物::new(識別子, 名前, 人物を置いた位置::new(チャンク, チャンクの中の位置)))
    }

    fn try_read長さ(&mut self) -> Result<メートル, 置いた人物の名簿のreadError> {
        Ok(メートル::try_new(self.読み手.try_read_f32()?)?)
    }
}
