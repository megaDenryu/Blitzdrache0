import type { ワールド編集状態 } from './編集モデル/index.ts'
import type { チャンク編集画面部品 } from './画面/index.ts'
import type { チャンク編集状態 } from './チャンク編集状態.ts'
import { 見下ろし図のパネルを同期する } from './見下ろし図のパネルを同期する.ts'

// 編集モデルの状態変化を三次元描画部品および2つの区画(エディタ領域の操作帯・
// 右サイドバーのインスペクター)へ一括同期する。
export class チャンク編集同期サービス {
    public constructor(
        private readonly _モデル: ワールド編集状態,
        private readonly _UI状態: チャンク編集状態,
        private readonly _部品: チャンク編集画面部品,
    ) {}

    public 全体を同期する(): void {
        this.地形を同期する()
        this.散布を同期する()
        this.UIを同期する()
    }

    public 地形を同期する(): void {
        const チャンク = this._モデル.チャンクを取得する(this._UI状態.対象チャンク座標)
        this._部品.三次元ビュー.地形.高さ場を更新する(チャンク.高さ場)
        this._部品.三次元ビュー.地形.地表材質を更新する()
        this._部品.見下ろし図.地形を受け取る(チャンク.高さ場, チャンク.地表材質)
    }

    public 散布を同期する(): void {
        const チャンク = this._モデル.チャンクを取得する(this._UI状態.対象チャンク座標)
        const 個体一覧 = チャンク.calc散布の個体一覧()
        this._部品.三次元ビュー.散布.散布の個体を更新する(個体一覧, チャンク.高さ場)
        this._部品.インスペクター.部品.散布.本数を更新する(個体一覧.length)
    }

    public UIを同期する(): void {
        const チャンク = this._モデル.チャンクを取得する(this._UI状態.対象チャンク座標)
        this._部品.操作帯.表示を更新する(this._UI状態.モード, this._UI状態.取り消し履歴スタック.length > 0, this._UI状態.表示面)
        this._部品.表示面を切り替える(this._UI状態.表示面)
        this._部品.インスペクター.モードに応じて表示する(this._UI状態.モード)
        見下ろし図のパネルを同期する(this._部品, this._UI状態, チャンク)
    }

}
