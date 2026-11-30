//! カタログの受け手: イベントループが呼ぶ受け手。ウインドウを1つ開き、描くたびに、動かし方(ふだんか書き出しか)に従って状態を進めて画面を描かせる。
//! ウインドウの出来事の受け取りは、外部トレイト(winit の `ApplicationHandler`)の実装であり、別のファイルへ分ける。
//! ウインドウと失敗の理由は、受け手の段階(未起動・動作中・失敗・閉じた)として1つの値で持つ。書き出しが全部の絵を書き終えたら、閉じた段階にしてイベントループを終える。
#[path = "カタログの受け手def/カタログの動かし方def.rs"]
mod カタログの動かし方def;
#[path = "カタログの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;
#[path = "カタログの受け手def/受け手の段階def.rs"]
mod 受け手の段階def;

use std::time::Instant;

use winit::event_loop::ActiveEventLoop;

use self::カタログの動かし方def::カタログの動かし方;
use self::受け手の段階def::受け手の段階;
use crate::カタログerrordef::カタログError;
use crate::カタログの書き出しdef::描画の後の進み;
use crate::カタログの状態def::カタログの状態;
use crate::起動の指定def::起動の指定;

pub(crate) struct カタログの受け手 {
    状態: カタログの状態,
    動かし方: カタログの動かし方,
    段階: 受け手の段階,
}

impl カタログの受け手 {
    /// 起動の指定から受け手を作る。書き出しのときは、ここで出力フォルダーを空にし、最初の絵のデザインを選ぶ。
    pub(crate) fn try_from起動の指定(指定: 起動の指定) -> Result<Self, カタログError> {
        let mut 状態 = カタログの状態::new();
        let 動かし方 = カタログの動かし方::try_from起動の指定(指定, &mut 状態)?;
        Ok(Self { 状態, 動かし方, 段階: 受け手の段階::未起動 })
    }

    pub(crate) fn try_into結果(self) -> Result<(), カタログError> {
        self.段階.try_into結果()
    }

    // 描画1回ぶん、動かし方に従って状態を進めて描かせる。書き出しが全部の絵を書き終えたら閉じ、失敗したら失敗として終える。
    fn 描いて進める(&mut self, イベントループ: &ActiveEventLoop, 今: Instant) {
        let Some(ウインドウ) = self.段階.動作中のウインドウmut() else { return };
        match self.動かし方.try_描く(&mut self.状態, ウインドウ, 今) {
            Ok(描画の後の進み::続ける) => {}
            Ok(描画の後の進み::書き出しを終えた) => self.閉じて終える(イベントループ),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    // ウインドウが閉じられたときに、動かし方が閉じてよいなら閉じた段階に、書き出しの途中なら失敗にして終える。
    fn 閉じられたら終える(&mut self, イベントループ: &ActiveEventLoop) {
        match self.動かし方.check閉じてよいこと() {
            Ok(()) => self.閉じて終える(イベントループ),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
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
