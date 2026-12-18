//! @explain @contract 前に出す頼みの待ち受け。127.0.0.1 の OS が選ぶ番号で TCP の待ち受けを開き、専用のスレッドで頼みを受ける。
//! スレッドはプロセスの終わりまで動き、止める操作は持たない。待ち受けるのは前に出す頼みだけであり、プロセスが終わるときは OS が待ち受けを閉じる。前に出す頼みの届け先のイベントループが終わったときは、スレッドが自分で終わる。

use std::net::{Ipv4Addr, TcpListener};
use std::sync::Arc;

use blitz_editor_core::プロジェクトの識別子;
use blitz_editor_gateway::ポート番号;

use super::前に出す頼みの受け手def::前に出す頼みの受け手;
use super::前に出す頼みの待ち受けの開始error::前に出す頼みの待ち受けの開始Error;
use crate::前に出す頼みの届け先def::前に出す頼みの届け先;

/// @proof 前に出す頼みの待ち受けとは、別のプロセスからの前に出す頼みを受けるために開いている、127.0.0.1 の TCP の待ち受けと、それを受けるスレッドのことである。この値から、待ち受けている番号を読み出せる。
pub(crate) struct 前に出す頼みの待ち受け {
    ポート: ポート番号,
}

impl 前に出す頼みの待ち受け {
    /// @explain 待ち受けを開き、頼みを受けるスレッドを始める。識別子は、頼みの識別子と比べる自分の識別子であり、識別子を持たないランチャーは無しを渡す。頼みを受けて識別子が同じなら、届け先へ届ける。
    pub(crate) fn try_始める(識別子: Option<プロジェクトの識別子>, 届け先: Arc<dyn 前に出す頼みの届け先>) -> Result<Self, 前に出す頼みの待ち受けの開始Error> {
        let 待ち受け = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|失敗| 前に出す頼みの待ち受けの開始Error::待ち受けを開けない { 説明: 失敗.to_string() })?;
        let 選ばれた番号 = 待ち受け.local_addr().map_err(|失敗| 前に出す頼みの待ち受けの開始Error::待ち受けを開けない { 説明: 失敗.to_string() })?.port();
        let ポート = ポート番号::try_new(選ばれた番号).map_err(|失敗| 前に出す頼みの待ち受けの開始Error::待ち受けを開けない { 説明: 失敗.to_string() })?;
        let 受け手 = 前に出す頼みの受け手::from待ち受けと識別子と届け先(待ち受け, 識別子, 届け先);
        std::thread::Builder::new()
            .name("前に出す頼みの待ち受け".to_owned())
            .spawn(move || 受け手.接続を受け続ける())
            .map_err(|失敗| 前に出す頼みの待ち受けの開始Error::スレッドを始められない { 説明: 失敗.to_string() })?;
        Ok(Self { ポート })
    }

    /// @explain 待ち受けている番号。実行中の連絡先へ書き、別のプロセスが頼むときの宛先に使う。
    pub(crate) fn ポート(&self) -> ポート番号 {
        self.ポート
    }
}
