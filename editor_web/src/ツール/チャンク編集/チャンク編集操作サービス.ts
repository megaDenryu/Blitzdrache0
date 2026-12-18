import type { 編集コマンド } from '../../生成/編集資源契約.ts'
import type { ワールド編集状態 } from './編集モデル/index.ts'
import { apply編集コマンド, apply差し戻し } from './操作コマンド/index.ts'
import type { チャンク編集状態 } from './チャンク編集状態.ts'
import type { チャンク編集同期サービス } from './チャンク編集同期サービス.ts'
import type { 編集モード } from './画面/index.ts'
import { 見下ろし図で編集するモードか } from './画面/パネル/モード切替/モード定義.ts'

// 操作コマンドの適用・取り消しおよびドメイン操作の振り分けを担当するサービス。
export class チャンク編集操作サービス {
    public constructor(
        private readonly _モデル: ワールド編集状態,
        private readonly _UI状態: チャンク編集状態,
        private readonly _同期: チャンク編集同期サービス,
    ) {}

    public コマンドを実行する(コマンド: 編集コマンド): void {
        const 差し戻し = apply編集コマンド(this._モデル, コマンド)
        this._UI状態.取り消し断片を積む(差し戻し)
        this._同期.全体を同期する()
    }

    // モードとボタンの表示をそろえる。
    // 見下ろし図で編集するモードを三次元の表示中に選んだら表示面も見下ろし図へ移す。逆向きは移さない(判断13)。
    public モードを移す(モード: 編集モード): void {
        this._UI状態.モード = モード
        if (見下ろし図で編集するモードか(モード)) this._UI状態.表示面 = '見下ろし図'
        this._同期.UIを同期する()
    }

    public 直前の操作を取り消す(): void {
        const 差し戻し = this._UI状態.取り消し断片を取り出す()
        if (差し戻し !== undefined) {
            apply差し戻し(this._モデル, 差し戻し)
            this._同期.全体を同期する()
        }
    }

}
