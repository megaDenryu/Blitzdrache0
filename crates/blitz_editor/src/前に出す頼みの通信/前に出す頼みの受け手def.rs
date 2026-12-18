//! @explain @contract 前に出す頼みの受け手: 待ち受けのスレッドが所有する状態(待ち受け・自分の識別子・届け先)と、接続を受けて頼みを届ける工程。
//! 接続を1つずつ受け、読み取りの時間と1行の長さに上限を掛けて頼みを読み、頼みの識別子が自分の識別子と同じときだけ届け先へ届けて「前に出す」と返し、違えば「識別子が違う」と返す。読めない頼みには返事をせずに閉じる。

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use blitz_editor_core::プロジェクトの識別子;

use super::前に出す返事の通信の形def::{前に出す返事の種類, 前に出す返事の通信の形};
use super::前に出す頼みの通信の形def::前に出す頼みの通信の形;
use super::行を読む;
use crate::前に出す頼みの届け先def::前に出す頼みの届け先;

// @explain @purpose 接続を受けるのに失敗した後に置く間隔。失敗が続くときに、受け付けを全力で繰り返さないためである。
const 受け付けに失敗した後の間隔: Duration = Duration::from_millis(50);

// @explain 頼みを1つ受けた後の、届け先の様子。
enum 頼みを受けた後の届け先 {
    開いている,
    閉じている,
}

/// @proof 前に出す頼みの受け手とは、待ち受けのスレッドが所有する、127.0.0.1 の待ち受けと、頼みの識別子と比べる自分の識別子(識別子を持たないランチャーは無し)と、頼みを届ける届け先の組のことである。
pub(super) struct 前に出す頼みの受け手 {
    待ち受け: TcpListener,
    自分の識別子: Option<プロジェクトの識別子>,
    届け先: Arc<dyn 前に出す頼みの届け先>,
}

impl 前に出す頼みの受け手 {
    pub(super) fn from待ち受けと識別子と届け先(待ち受け: TcpListener, 自分の識別子: Option<プロジェクトの識別子>, 届け先: Arc<dyn 前に出す頼みの届け先>) -> Self {
        Self { 待ち受け, 自分の識別子, 届け先 }
    }

    /// @explain 接続を受け続ける。届け先のイベントループが終わったら、スレッドの本体から戻る。
    pub(super) fn 接続を受け続ける(self) {
        for 接続 in self.待ち受け.incoming() {
            match 接続 {
                Ok(接続) => {
                    if let 頼みを受けた後の届け先::閉じている = self.頼みを1つ受けて返事を書く(接続) {
                        return;
                    }
                }
                Err(失敗) => {
                    log::warn!("[blitz_editor] 前に出す頼みの接続を受けられなかった: {失敗}");
                    std::thread::sleep(受け付けに失敗した後の間隔);
                }
            }
        }
    }

    // @explain @contract 接続から頼みを読み、識別子を比べて、届け先へ届けるか断るかを決め、返事を書く。届け先が閉じていれば、返事を書かずに知らせる。
    fn 頼みを1つ受けて返事を書く(&self, mut 接続: TcpStream) -> 頼みを受けた後の届け先 {
        let 行 = match 行を読む::try_read1行(&mut 接続) {
            Ok(行) => 行,
            Err(失敗) => {
                log::warn!("[blitz_editor] 前に出す頼みの1行を読めなかったため、返事をせずに閉じた: {失敗}");
                return 頼みを受けた後の届け先::開いている;
            }
        };
        let 頼みの識別子 = match 前に出す頼みの通信の形::try_from_jsonバイト列(&行).and_then(|頼み| 頼み.try_to識別子()) {
            Ok(識別子) => 識別子,
            Err(失敗) => {
                log::warn!("[blitz_editor] 前に出す頼みを読めなかったため、返事をせずに閉じた: {失敗}");
                return 頼みを受けた後の届け先::開いている;
            }
        };
        let 返事 = if 頼みの識別子 == self.自分の識別子 {
            if self.届け先.try_頼みを届ける().is_err() {
                return 頼みを受けた後の届け先::閉じている;
            }
            前に出す返事の種類::前に出す
        } else {
            前に出す返事の種類::識別子が違う
        };
        返事を書く(&mut 接続, 返事);
        頼みを受けた後の届け先::開いている
    }
}

// @explain @contract 返事の1行を書く。書けなかったときはログへ出し、待ち受けは止めない。頼んだ側は返事が無いまま時間切れになる。
fn 返事を書く(接続: &mut TcpStream, 返事: 前に出す返事の種類) {
    let 行 = match 前に出す返事の通信の形::from返事(返事).try_to1行() {
        Ok(行) => 行,
        Err(失敗) => {
            log::warn!("[blitz_editor] 前に出す頼みの返事の1行を作れなかった: {失敗}");
            return;
        }
    };
    if let Err(失敗) = 接続.write_all(&行) {
        log::warn!("[blitz_editor] 前に出す頼みの返事を書けなかった: {失敗}");
    }
}
