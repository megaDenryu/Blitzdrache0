//! @proof @explain @contract @external カタログの受け手: イベントループが呼ぶ受け手。ウインドウを1つ開き、描くたびに、描き方(人が見るか書き出しか)に従って状態を進めて画面を描かせる。
//! ウインドウの出来事の受け取りは、外部トレイト(winit の `ApplicationHandler`)の実装であり、別のファイルへ分ける。
//! ウインドウと失敗の理由は、受け手の段階(未起動・動作中・失敗・閉じた)として1つの値で持つ。書き出しが全部の絵を書き出したら、閉じた段階にしてイベントループを終える。
//! 書き出しの起動では、全部の絵を書き出したときだけを成功にする。ウインドウが閉じられても、イベントループが受け手の知らない理由で終わっても、書き出しの途中なら失敗である。
#[path = "カタログの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;
#[path = "カタログの受け手def/受け手の描き方def.rs"]
mod 受け手の描き方def;
#[path = "カタログの受け手def/受け手の段階def.rs"]
mod 受け手の段階def;

use std::time::Instant;

use winit::event_loop::ActiveEventLoop;

use self::受け手の描き方def::受け手の描き方;
use self::受け手の段階def::受け手の段階;
use crate::カタログerror::カタログError;
use crate::カタログのウインドウdef::カタログのウインドウ;
use crate::カタログの書き出しdef::{カタログの書き出しError, 描画の後の動き};
use crate::カタログの状態def::カタログの状態;
use crate::起動の指定def::起動の指定;

pub(crate) struct カタログの受け手 {
    状態: カタログの状態,
    描き方: 受け手の描き方,
    段階: 受け手の段階,
}

impl カタログの受け手 {
    /// @explain 起動の指定から受け手を作る。書き出しのときは、ここで出力フォルダーを空にし、最初の頁のデザインと頁の候補を状態へ設定する。
    pub(crate) fn try_from起動の指定(指定: 起動の指定) -> Result<Self, カタログError> {
        let mut 状態 = カタログの状態::new();
        let 描き方 = 受け手の描き方::try_from起動の指定(指定, &mut 状態)?;
        Ok(Self {
            状態, 描き方, 段階: 受け手の段階::未起動
        })
    }

    /// @contract イベントループが終わった後の結果。失敗して終えたらその理由を、書き出しの途中で終わったら失敗を返す。
    pub(crate) fn try_into結果(self) -> Result<(), カタログError> {
        self.段階.try_into結果()?;
        if self.描き方.書き出しの途中か() {
            return Err(カタログの書き出しError::全部の絵を書き出す前にイベントループが終わった.into());
        }
        Ok(())
    }

    // @explain ウインドウを開き、描き方に従って日本語フォントを設定する。
    fn try_ウインドウを開く(&self, イベントループ: &ActiveEventLoop) -> Result<カタログのウインドウ, カタログError> {
        let ウインドウ = カタログのウインドウ::try_fromイベントループと最初のデザインと求める大きさ(イベントループ, self.状態.デザイン(), self.描き方.ウインドウに求める大きさ())?;
        self.描き方.try_日本語フォントを設定する(&ウインドウ)?;
        Ok(ウインドウ)
    }

    // @explain 描画1回ぶん、描き方に従って状態を進めて描かせる。書き出しが全部の絵を書き出したら閉じ、失敗したら失敗として終える。
    fn 描いて進める(&mut self, イベントループ: &ActiveEventLoop, 今: Instant) {
        let Some(ウインドウ) = self.段階.動作中のウインドウmut() else { return };
        match self.描き方.try_描く(&mut self.状態, ウインドウ, 今) {
            Ok(描画の後の動き::続ける) => {}
            Ok(描画の後の動き::書き出しを終えた) => self.閉じて終える(イベントループ),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    // @explain ウインドウが閉じられたときに、書き出しの途中でなければ閉じた段階に、書き出しの途中なら失敗にして終える。
    fn 閉じられたら終える(&mut self, イベントループ: &ActiveEventLoop) {
        if self.描き方.書き出しの途中か() {
            self.失敗して終える(イベントループ, カタログの書き出しError::全部の絵を書き出す前にウインドウが閉じられた.into());
        } else {
            self.閉じて終える(イベントループ);
        }
    }

    fn 閉じて終える(&mut self, イベントループ: &ActiveEventLoop) {
        self.段階 = 受け手の段階::閉じた;
        イベントループ.exit();
    }

    fn 失敗して終える(&mut self, イベントループ: &ActiveEventLoop, 理由: カタログError) {
        self.段階 = 受け手の段階::失敗(Box::new(理由));
        イベントループ.exit();
    }
}
