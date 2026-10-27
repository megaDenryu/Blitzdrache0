import type { 基準と保存の状態 } from '../../生成/Webの契約.ts'
import type { Web通信, 通信の結果 } from '../../通信/index.ts'
import type { コマンド送信の結果, 編集ファイルの窓口 } from '../道具のページの契約/index.ts'
import type { 文書タブ } from '../モデル/文書タブ.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { 文書タブの同期係 } from './文書タブの同期係.ts'
import type { 送信の失敗を扱う係 } from './送信の失敗を扱う係.ts'

// タブの窓口とは、1つの文書タブの道具のページへ渡す、編集ファイルの窓口の実装のことである。
// 送るときに、そのタブの今の基準を付ける。道具のページは基準を知らない。
export class タブの窓口 implements 編集ファイルの窓口 {
    constructor(
        private readonly タブ: 文書タブ,
        private readonly 通信: Web通信,
        private readonly モデル: シェルのモデル,
        private readonly 同期係: 文書タブの同期係,
        private readonly 失敗の扱い: 送信の失敗を扱う係,
    ) {}

    // 切れている間は送らない。ブラウザの中に送っていない編集を溜めず、入力の途中の文は道具のページの状態に残る。
    async コマンドの列を送る(コマンドの列: readonly unknown[]): Promise<コマンド送信の結果> {
        if (this.モデル.接続の状態() !== '接続している') {
            this.モデル.知らせる('切れているため、送れなかった。入力の途中の文は残してある。つながってから送り直す')
            return { 種類: '切れていて送れなかった' }
        }
        return this.結果を写す(await this.通信.コマンドを送信する({ 基準: this.タブ.基準(), コマンドの列: [...コマンドの列] }))
    }

    private async 結果を写す(結果: 通信の結果<基準と保存の状態>): Promise<コマンド送信の結果> {
        if (結果.種類 !== '成功') {
            return this.失敗の扱い.扱う(this.タブ, 'コマンドの送信', 結果)
        }
        this.タブ.保存済みかを写す(結果.値.基準, 結果.値.保存済みか)
        await this.同期係.取得し直す(this.タブ)
        return { 種類: '適用した' }
    }
}
