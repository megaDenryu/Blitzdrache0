//! キーかボタン: 台本の「押す・離す・押して離す」が名指す、キーボードのキー1つかマウスのボタン1つ。名前と、エディターに行わせる人の入力との対応は、このファイルの1か所が持つ。
//! キーの名前は、ゲームの開発用の実行ファイルの入力の台本(`--input-script`)と同じく winit の `KeyCode` の名前にし、同じキーだけを受け付ける。キーを足すときは、`blitz_app_dev` の `入力の台本def/キーの名前.rs` と、親のファイルの `台本の書き方` と合わせて書き換える。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor::起動の入口::{マウスのボタンKind, メインのウインドウへのキーの操作, メインのウインドウへの人の入力, 開発用の起動が行わせる操作};
use winit::keyboard::KeyCode;

/// キーかボタンとは、台本が押すか離す、キーボードのキー1つ(キーボード上の物理位置)かマウスのボタン1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum キーかボタン {
    キー(KeyCode),
    ボタン(マウスのボタンKind),
}

impl M不変Data for キーかボタン {}
impl MValueObject for キーかボタン {}

impl キーかボタン {
    /// 台本に書いたキーかボタンの名前を読む。受け付けない名前なら None を返す。
    pub(super) fn parse名前(名前: &str) -> Option<Self> {
        let ボタン = match 名前 {
            "左ボタン" => マウスのボタンKind::左,
            "右ボタン" => マウスのボタンKind::右,
            "真ん中ボタン" => マウスのボタンKind::真ん中,
            キーの名前 => return findキー(キーの名前).map(Self::キー),
        };
        Some(Self::ボタン(ボタン))
    }

    /// キーボードのキーか。キーはゲームが入力を受け取っているあいだだけ、ボタンは再生中だけ行わせる。
    pub(super) fn キーか(self) -> bool {
        matches!(self, Self::キー(_))
    }

    /// 人がこのキーかボタンを押したときと同じ、エディターに行わせる操作。
    pub(super) fn to押す操作(self) -> 開発用の起動が行わせる操作 {
        match self {
            Self::キー(コード) => 開発用の起動が行わせる操作::メインのウインドウへのキーの操作(メインのウインドウへのキーの操作::押す(コード)),
            Self::ボタン(ボタン) => 開発用の起動が行わせる操作::メインのウインドウへの人の入力(メインのウインドウへの人の入力::マウスのボタンを押す(ボタン)),
        }
    }

    /// 人がこのキーかボタンを離したときと同じ、エディターに行わせる操作。
    pub(super) fn to離す操作(self) -> 開発用の起動が行わせる操作 {
        match self {
            Self::キー(コード) => 開発用の起動が行わせる操作::メインのウインドウへのキーの操作(メインのウインドウへのキーの操作::離す(コード)),
            Self::ボタン(ボタン) => 開発用の起動が行わせる操作::メインのウインドウへの人の入力(メインのウインドウへの人の入力::マウスのボタンを離す(ボタン)),
        }
    }
}

// 台本に書いたキーの名前に対応する winit のキーを探す。受け付けないキーの名前なら None を返す。
fn findキー(名前: &str) -> Option<KeyCode> {
    let キー = match 名前 {
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Space" => KeyCode::Space,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "ShiftLeft" => KeyCode::ShiftLeft,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "KeyW" => KeyCode::KeyW,
        "KeyA" => KeyCode::KeyA,
        "KeyS" => KeyCode::KeyS,
        "KeyD" => KeyCode::KeyD,
        "KeyQ" => KeyCode::KeyQ,
        "KeyE" => KeyCode::KeyE,
        _ => return None,
    };
    Some(キー)
}
