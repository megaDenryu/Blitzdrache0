//! @explain @purpose @contract 標準入力の見張り: 標準入力が閉じる(EOF)まで読み捨てるスレッドを始め、閉じたらイベントループへ「終える」の出来事を送る。
//! 画面なしの起動を止める入口である。起動した側が標準入力を閉じると、エディターが終わる。標準入力へ流れた中身は使わない。

use std::io;
use std::thread;

use winit::event_loop::EventLoopProxy;

use crate::エディターのイベントループへ送る出来事def::エディターのイベントループへ送る出来事;

/// @explain 標準入力が閉じたらイベントループへ終える出来事を送るスレッドを始める。読み取りの失敗も、これ以上読めないので閉じたものとして扱う。イベントループが先に終わっていれば、送りの失敗は無視する。
pub(super) fn 標準入力が閉じたら終えるよう知らせる(出来事の送り手: EventLoopProxy<エディターのイベントループへ送る出来事>) -> io::Result<()> {
    thread::Builder::new().name("標準入力の見張り".to_string()).spawn(move || {
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        let _ = 出来事の送り手.send_event(エディターのイベントループへ送る出来事::終える);
    })?;
    Ok(())
}
