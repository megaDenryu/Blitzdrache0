//! 連絡先を待って読む工程。入力はプロジェクトフォルダーのディレクトリ、出力は読めた連絡先か、待っても読めなかった理由である。
//! 頼む側は、ロックが取られているのに連絡先が無いか読めないとき、起動の途中(ロックを取ってから連絡先を書くまで)と重なったと考えて、連絡先を最大2秒、50ミリ秒ごとに読み直してから諦める。内容の誤りと版の断りは、待っても変わらないので待たない。
//! 根拠: 入力から答えを返す独立した工程であり、型の状態を進める局面ではない(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。

use std::time::{Duration, Instant};

use blitz_editor_core::絶対ディレクトリパス;

use super::エディターの連絡先;
use super::連絡先のreaderrordef::連絡先のreadError;

const 読み直しを続ける時間: Duration = Duration::from_secs(2);
const 読み直しの間隔: Duration = Duration::from_millis(50);

impl エディターの連絡先 {
    /// 連絡先を読む。無いか読めないときは、最大2秒、50ミリ秒ごとに読み直し、それでも読めなければ最後の失敗を返す。
    pub(crate) fn try_待って読む(フォルダー: &絶対ディレクトリパス) -> Result<Self, 連絡先のreadError> {
        let 期限 = Instant::now() + 読み直しを続ける時間;
        loop {
            match Self::try_read(フォルダー) {
                Err(失敗) if 失敗.待てば読めるようになりうるか() => {
                    let 残り = 期限.saturating_duration_since(Instant::now());
                    if 残り.is_zero() {
                        return Err(失敗);
                    }
                    std::thread::sleep(読み直しの間隔.min(残り));
                }
                結果 => return 結果,
            }
        }
    }
}
