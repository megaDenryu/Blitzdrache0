use winit::event_loop::EventLoopProxy;

use crate::エディターの利用者の出来事def::エディターの利用者の出来事;
use crate::エディターの起動エラーdef::エディターの起動Error;
use crate::プロジェクトの使い始めresultdef::プロジェクトの使い始めResult;
use crate::画面なしの起動def::画面なしの起動の指定;
use crate::起動の指定def::起動の指定;

// エディターの受け手にはランチャーの指定を渡せないよう、実行する直前に絞る。
pub(crate) enum エディターの実行指定 {
    ウィンドウを開く(起動の指定),
    画面なしで動かす(画面なしの起動の指定),
}

impl エディターの実行指定 {
    /// この指定の起動が使うプロジェクトを使い始める。出来事の送り手は、前に出す頼みを受ける人が編集する起動だけが使う。
    pub(crate) fn try_プロジェクトを使い始める(&self, 出来事の送り手: &EventLoopProxy<エディターの利用者の出来事>) -> Result<プロジェクトの使い始めResult, エディターの起動Error> {
        match self {
            Self::ウィンドウを開く(指定) => 指定.try_プロジェクトを使い始める(出来事の送り手),
            Self::画面なしで動かす(指定) => 指定.try_プロジェクトを使い始める().map(プロジェクトの使い始めResult::from使い始めたプロジェクト),
        }
    }
}
