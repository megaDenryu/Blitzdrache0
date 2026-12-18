//! @explain @contract @see 外の様子の時機: メインのウインドウが前にあるかと、次に外の様子を調べる時刻を持ち、いつ調べるかを答える型。時刻は呼び出し側が渡し、この型は時計を読まない。
//! メインのウインドウがフォーカスを得たときにすぐ調べ、前にあるあいだは、最後に調べてから2秒たつごとに調べる。メインでないウインドウにフォーカスがあるときと、メインのウインドウが前にないときは調べない。
//! イベントループの待ち方は、エディターが待機に入る前に1か所で決める流れへ、次に調べる時刻を足して決める(`待ち方へ足す`)。この型は `set_control_flow` を呼ばない。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E4」。

use std::time::{Duration, Instant};

use winit::event_loop::ControlFlow;

/// @explain 前にあるあいだに外の様子を調べる間隔。
const 調べる間隔: Duration = Duration::from_secs(2);

/// @proof @purpose 外の様子の時機とは、メインのウインドウが前にあるか(フォーカスを持つか)と、次に外の様子を調べる時刻(前にあるときだけある)と、次の調べがフォーカスを得た直後の回かの組のことである。出来事のたびに書き換えるため、設計解釈マーカーを付けない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 外の様子の時機 {
    前にあるか: bool,
    次に調べる時刻: Option<Instant>, // 前にないときは無い。前にあるあいだは、直近の調べの2秒後(フォーカスを得た直後は今)
    フォーカスを得た直後か: bool,    // 次の調べが、メインのウインドウがフォーカスを得た直後の回か。調べると偽に戻る
}

impl 外の様子の時機 {
    /// @explain エディターを開いた時点で、メインのウインドウが前にあるかどうかから作る。前にあるなら、すぐ調べる。
    pub(super) fn from前にあるか(前にあるか: bool, 今: Instant) -> Self {
        Self {
            前にあるか,
            次に調べる時刻: 前にあるか.then_some(今),
            フォーカスを得た直後か: 前にあるか,
        }
    }

    /// @explain メインのウインドウのフォーカスが変わった。得たならすぐ調べ、失ったなら調べない。
    pub(super) fn onフォーカスが変わった(&mut self, 得たか: bool, 今: Instant) {
        *self = Self::from前にあるか(得たか, 今);
    }

    /// @explain 次の調べが、メインのウインドウがフォーカスを得た直後の回か。移った先を探す時機の1つである。
    pub(super) fn フォーカスを得た直後か(&self) -> bool {
        self.フォーカスを得た直後か
    }

    pub(super) fn 調べる時か(&self, 今: Instant) -> bool {
        self.次に調べる時刻.is_some_and(|時刻| 時刻 <= 今)
    }

    /// @explain 外の様子を調べた。前にあるなら、次に調べる時刻を2秒後にする。
    pub(super) fn on調べた(&mut self, 今: Instant) {
        self.次に調べる時刻 = self.前にあるか.then_some(今 + 調べる間隔);
        self.フォーカスを得た直後か = false;
    }

    /// @explain @contract イベントループが待機するときの流れへ、次に調べる時刻に起きる予定を足した流れを返す。描画の都合で決めた流れより早く起きる必要があるときだけ、起きる時刻を早める。
    pub(super) fn 待ち方へ足す(&self, 流れ: ControlFlow) -> ControlFlow {
        let Some(調べる時刻) = self.次に調べる時刻 else {
            return 流れ;
        };
        match 流れ {
            ControlFlow::Wait => ControlFlow::WaitUntil(調べる時刻),
            ControlFlow::WaitUntil(描く時刻) => ControlFlow::WaitUntil(描く時刻.min(調べる時刻)),
            ControlFlow::Poll => ControlFlow::Poll,
        }
    }
}
