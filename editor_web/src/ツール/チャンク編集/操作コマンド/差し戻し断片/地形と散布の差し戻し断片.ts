import type { チャンク座標, 散布の設定 } from '../../../../生成/編集資源契約.ts'
import type { 下書きと正本の揃い } from '../../編集モデル/index.ts'

// 高さ場・地表材質・散布に対する操作の、変更前情報。格子は丸ごとの複製で持つ。
// 高さ場か地表材質を書き換える操作は見下ろし図の下書きと正本の揃いも「正本が新しい」へ変えるため、変更前の揃いを持って戻す。

export type 造成筆致差し戻し = {
    readonly 種類: '造成筆致'
    readonly 対象チャンク: チャンク座標 | null
    readonly 変更前格子データ: Float32Array
    readonly 変更前の揃い: 下書きと正本の揃い | null
}
export type 材質の筆致差し戻し = {
    readonly 種類: '材質の筆致'
    readonly 対象チャンク: チャンク座標
    readonly 変更前材質データ: Uint8Array
    readonly 変更前の揃い: 下書きと正本の揃い
}
export type 散布設定を変更する差し戻し = {
    readonly 種類: '散布設定を変更する'
    readonly チャンク座標: チャンク座標
    readonly 変更前設定: 散布の設定
}
export type 急勾配を岩肌へベイクする差し戻し = {
    readonly 種類: '急勾配を岩肌へベイクする'
    readonly チャンク座標: チャンク座標
    readonly 変更前材質データ: Uint8Array
    readonly 変更前の揃い: 下書きと正本の揃い
}

export type 地形と散布の差し戻し断片 =
    | 造成筆致差し戻し
    | 材質の筆致差し戻し
    | 散布設定を変更する差し戻し
    | 急勾配を岩肌へベイクする差し戻し
