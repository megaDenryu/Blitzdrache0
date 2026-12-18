//! @explain @coupled @see 世界のファイルを変える1回の操作。資源ごとのコマンドを選択肢に持ち、層3の `編集できるファイル` の実装は選択肢ごとにその資源のモジュールの検査と適用と取り消しを呼ぶ。
//! 機能(地表ペイント・道路・建物・散布・見下ろし図・動物・世界の木)を足す実装員は、自分の資源のコマンドの型を作り、ここへ選択肢を1つ足し、確認済みの書き換え・取り消しの材料・検査の失敗の列挙へも同じ名前の選択肢を1つずつ足す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「コアの足し方(全機能共通)」。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::アセットの識別子;

use crate::地表材質::材質Command;
use crate::見下ろし図::{確かめた見下ろし図のコマンド, 見下ろし図Command};
use crate::道路::道路Command;
use crate::{世界のファイル, 世界のファイルのコマンドの確認Error, 確かめた建物のコマンド, 確かめた散布のコマンド, 確かめた造成, 確認済みの世界のファイルのコマンド, 造成Command};
use crate::{世界の木Command, 動物Command, 建物Command, 散布Command, 確かめた動物のコマンド, 確認済みの世界の木のコマンド, 選んでいる配置情報};

#[derive(Debug, Clone, PartialEq)]
pub enum 世界のファイルCommand {
    /// @explain 世界の格子の高さをブラシの1回の動きで変える。
    造成(造成Command),
    /// @explain 世界の格子の材質を、材質のブラシの1回のドラッグか急勾配の岩肌ベイクで変える。
    材質(材質Command),
    /// @explain 1つのチャンクの建物を置く・動かす・消すか、その足元を平坦化する。
    建物(建物Command),
    /// @explain 1つのチャンクの散布の設定を変える。
    散布(散布Command),
    /// @explain チャンクの道路Listを変えるか、道路に合わせて高さか泥を変える。
    道路(道路Command),
    /// @explain 1つのチャンクの見下ろし図の下書きを変えるか、下書きと正本の間で生成するか導く。
    見下ろし図(見下ろし図Command),
    /// @explain 世界の動物を置く・Transformか名前を置き換える・消す。
    動物(動物Command),
    /// @explain 世界の木のプレハブのインスタンスを置く・動かす・消す・名前を付ける・順を変える・複製する・公開パラメータの値か参照先を変える。
    世界の木(世界の木Command),
    /// @explain 世界のファイル自身のアセットの識別子を、新しい識別子に置き換える。名前を付けて保存するときに、新しい保存先のファイルへ新しい識別子を振る。履歴に積まれない。
    アセットの識別子を振り直す {
        /// @explain 新しいアセットの識別子。世界のファイルの種類が乱数から作って渡す。
        新しい識別子: アセットの識別子,
    },
}

impl M不変Data for 世界のファイルCommand {}
impl MStateMachineCommandInput for 世界のファイルCommand {}
impl MCommand for 世界のファイルCommand {}

impl 世界のファイルCommand {
    /// @explain @purpose 建物か動物を置くか複製するコマンドなら、置いた物を指す選んでいる配置情報。ほかのコマンドなら無い。層6が置いた物を選ぶために読む。
    pub fn find置いた配置情報(&self) -> Option<選んでいる配置情報> {
        match self {
            Self::建物(建物) => 建物.置く建物の識別子().cloned().map(選んでいる配置情報::建物),
            Self::動物(動物) => 動物.置く動物の識別子().cloned().map(選んでいる配置情報::動物),
            Self::造成(_) | Self::材質(_) | Self::散布(_) | Self::道路(_) | Self::見下ろし図(_) | Self::世界の木(_) | Self::アセットの識別子を振り直す { .. } => None,
        }
    }

    // @explain @purpose @contract 今の世界のファイルで、選択肢の資源のモジュールの検査を行う。ドラッグ中の仮の地形と仮の材質は検査を通らない押し当てを列へ入れないため、それらから作ったコマンドは必ず通る。
    pub(crate) fn check世界のファイル(&self, ファイル: &世界のファイル) -> Result<確認済みの世界のファイルのコマンド, 世界のファイルのコマンドの確認Error> {
        Ok(match self {
            Self::造成(造成) => {
                造成.check世界の高さの格子(ファイル.高さの格子())?;
                確認済みの世界のファイルのコマンド::造成(確かめた造成::from確かめ終えたコマンド(造成.clone()))
            }
            Self::材質(材質) => 確認済みの世界のファイルのコマンド::材質(材質.check世界の材質の格子(ファイル.材質の格子())?),
            Self::建物(建物) => 確認済みの世界のファイルのコマンド::建物(確かめた建物のコマンド::check(建物, ファイル.区画割り(), ファイル.建物())?),
            Self::散布(散布) => 確認済みの世界のファイルのコマンド::散布(確かめた散布のコマンド::check(散布, ファイル.区画割り())?),
            Self::道路(道路) => 確認済みの世界のファイルのコマンド::道路(道路.check(ファイル.区画割り(), ファイル.道路())?),
            Self::見下ろし図(見下ろし図) => 確認済みの世界のファイルのコマンド::見下ろし図(確かめた見下ろし図のコマンド::check(見下ろし図, ファイル)?),
            Self::動物(動物) => 確認済みの世界のファイルのコマンド::動物(確かめた動物のコマンド::check(動物, ファイル.区画割り(), ファイル.動物())?),
            Self::世界の木(世界の木) => 確認済みの世界のファイルのコマンド::世界の木(確認済みの世界の木のコマンド::check(世界の木, ファイル.世界の木())?),
            Self::アセットの識別子を振り直す { 新しい識別子 } => 確認済みの世界のファイルのコマンド::アセットの識別子を振り直す { 新しい識別子: *新しい識別子 },
        })
    }
}

impl From<造成Command> for 世界のファイルCommand {
    fn from(コマンド: 造成Command) -> Self {
        Self::造成(コマンド)
    }
}

impl From<材質Command> for 世界のファイルCommand {
    fn from(コマンド: 材質Command) -> Self {
        Self::材質(コマンド)
    }
}

impl From<建物Command> for 世界のファイルCommand {
    fn from(コマンド: 建物Command) -> Self {
        Self::建物(コマンド)
    }
}

impl From<散布Command> for 世界のファイルCommand {
    fn from(コマンド: 散布Command) -> Self {
        Self::散布(コマンド)
    }
}

impl From<見下ろし図Command> for 世界のファイルCommand {
    fn from(コマンド: 見下ろし図Command) -> Self {
        Self::見下ろし図(コマンド)
    }
}

impl From<道路Command> for 世界のファイルCommand {
    fn from(コマンド: 道路Command) -> Self {
        Self::道路(コマンド)
    }
}

impl From<動物Command> for 世界のファイルCommand {
    fn from(コマンド: 動物Command) -> Self {
        Self::動物(コマンド)
    }
}

impl From<世界の木Command> for 世界のファイルCommand {
    fn from(コマンド: 世界の木Command) -> Self {
        Self::世界の木(コマンド)
    }
}
