//! @explain @contract ゲートウェイの起動Result: 人が編集する起動がゲートウェイを起動し直した結果が、設定どおりに起動したか、「このPCだけ」へ替えて起動したか、起動できなかったかの区別と、その結果をお知らせ欄で知らせる文。
//! 起動できなかったときも、エディターは止めず、ゲートウェイの無い状態で動く。

use super::ゲートウェイの起動し直しerror::ゲートウェイの起動し直しError;
use blitz_design::MResult;
use blitz_editor_gateway::ゲートウェイの起動Error;
use blitz_editor_view::{お知らせの文, 画面の文};

/// @explain ゲートウェイの起動Resultとは、設定どおりに起動したか、「同じネットワーク」の配信の IP アドレスを求められず(その理由を持つ)「このPCだけ」で起動したか、起動できなかったか(その理由を持つ)の区別のことである。
pub(crate) enum ゲートウェイの起動Result {
    起動した,
    このPCだけで起動した(std::io::Error),
    起動できなかった(ゲートウェイの起動し直しError),
}

impl MResult for ゲートウェイの起動Result {}

impl ゲートウェイの起動Result {
    /// @explain @contract 設定どおりに起動しなかったなら、お知らせ欄で知らせる失敗。設定どおりに起動したなら無い。
    pub(crate) fn intoお知らせの文(self) -> Option<お知らせの文> {
        match self {
            Self::起動した => None,
            Self::このPCだけで起動した(理由) => Some(お知らせの文::from起きたことと理由(
                画面の文::from定数("「同じネットワーク」でなく「このPCだけ」で待ち受けました。設定は替えていません。"),
                &ゲートウェイの起動Error::配信のIPアドレスを求められない(理由),
            )),
            Self::起動できなかった(理由) => Some(理由.起動できなかったお知らせ()),
        }
    }
}

impl ゲートウェイの起動し直しError {
    pub(super) fn 起動できなかったお知らせ(&self) -> お知らせの文 {
        お知らせの文::from起きたことと理由(画面の文::from定数("配信を始められなかったため、ブラウザからは使えません。"), self)
    }
}
