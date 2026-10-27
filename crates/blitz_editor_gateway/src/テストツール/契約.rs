//! 契約は、Web ゲートウェイの HTTP の入口と WebSocket の接続が守る取り決めを守る。他のサイトのページと DNS の付け替えから来た要求を断ること(同じネットワークの機器と、同じ PC で開いた他のサイトのページから、編集ファイルを読ませず書かせないため)と、今と違う基準の書き込みを断って編集ファイルを変えないこと(ブラウザが古い状態を見たまま書き込まないため)の2つである。

#[path = "契約/今と違う基準の書き込み.rs"]
mod 今と違う基準の書き込み;
#[path = "契約/他のサイトから来た要求.rs"]
mod 他のサイトから来た要求;

#[path = "契約/コマンド型のダミーの道具test準備.rs"]
pub(crate) mod コマンド型のダミーの道具test準備;
#[path = "契約/スレッドで回す届け先test準備.rs"]
pub(crate) mod スレッドで回す届け先test準備;
#[path = "契約/ダミーの道具を回すゲートウェイtest準備.rs"]
pub(crate) mod ダミーの道具を回すゲートウェイtest準備;
#[path = "契約/テスト用の利用者test準備.rs"]
pub(crate) mod テスト用の利用者test準備;
#[path = "契約/何も届けない届け先test準備.rs"]
pub(crate) mod 何も届けない届け先test準備;
#[path = "契約/受け取った応答test準備.rs"]
pub(crate) mod 受け取った応答test準備;
#[path = "契約/変更の通知の読み手test準備.rs"]
pub(crate) mod 変更の通知の読み手test準備;
#[path = "契約/手書きの要求test準備.rs"]
pub(crate) mod 手書きの要求test準備;
#[path = "契約/文書保管型のダミーの道具test準備.rs"]
pub(crate) mod 文書保管型のダミーの道具test準備;
