import type { 基準, 取り消しとやり直しの返事, 置き場からの相対パスの表記 } from '../../生成/Webの契約.ts'
import type { Web通信, 通信の結果 } from '../../通信/index.ts'
import type { ファイルタブ } from '../モデル/ファイルタブ.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { 保存先の一覧の取得係 } from './保存先の一覧の取得係.ts'
import type { ファイルタブの同期係 } from './ファイルタブの同期係.ts'
import type { 送信の失敗を扱う係 } from './送信の失敗を扱う係.ts'

// 編集の操作係とは、選んでいるファイルタブの編集ファイルへ、取り消し・やり直し・保存・名前を付けて保存を送る係のことである。この4つは道具に依らない入口であるため、道具のページではなくシェルが持つ。
// タブの今の基準で送るため、送る前に、そのタブの窓口が送っている途中のコマンドの送信が全部終わるのを待つ。ページの送信の列に積まれただけで窓口へ来ていない操作は待たない。
export class 編集の操作係 {
    constructor(
        private readonly 通信: Web通信,
        private readonly モデル: シェルのモデル,
        private readonly 同期係: ファイルタブの同期係,
        private readonly 失敗の扱い: 送信の失敗を扱う係,
        private readonly 一覧係: 保存先の一覧の取得係,
    ) {}

    取り消す(): Promise<void> {
        return this.取り消しかやり直す('取り消し', (基準) => this.通信.取り消す(基準), '取り消せる項目が無い')
    }

    やり直す(): Promise<void> {
        return this.取り消しかやり直す('やり直し', (基準) => this.通信.やり直す(基準), 'やり直せる項目が無い')
    }

    async 保存する(): Promise<void> {
        const タブ = this.送れるタブ()
        if (タブ === null) return
        if (!(await this.待った後も選んでいるか(タブ))) return
        const 結果 = await this.通信.保存する(タブ.基準())
        if (結果.種類 !== '成功') {
            await this.失敗の扱い.扱う(タブ, `「${タブ.名前()}」の保存`, 結果)
            return
        }
        タブ.保存済みかを写す(結果.値.基準, 結果.値.保存済みか)
        this.モデル.知らせる(`「${タブ.名前()}」を保存した`)
        await this.一覧係.取得し直す()
    }

    // 名前を付けて保存した編集ファイルは、版を進めずに保存先が替わる。返事の保存先をタブへ写し、保存先の一覧を取り直す。古い保存先のファイルは残る。
    async 名前を付けて保存する(保存先: 置き場からの相対パスの表記): Promise<void> {
        const タブ = this.送れるタブ()
        if (タブ === null) return
        if (!(await this.待った後も選んでいるか(タブ))) return
        const 結果 = await this.通信.名前を付けて保存する({ 基準: タブ.基準(), 保存先 })
        if (結果.種類 === '失敗' && 結果.分類 === '見つからない') {
            this.モデル.閉じられたタブを片付ける(タブ)
            return
        }
        if (結果.種類 !== '成功') {
            await this.失敗の扱い.開閉の失敗を扱う(タブ, `「${タブ.名前()}」を「${保存先}」へ名前を付けて保存すること`, 結果)
            return
        }
        タブ.保存先を写す(結果.値.基準, 保存先, 結果.値.保存済みか)
        this.モデル.知らせる(`「${保存先}」へ名前を付けて保存した`)
        await this.一覧係.取得し直す()
    }

    private async 取り消しかやり直す(
        操作: string,
        呼ぶ: (基準: 基準) => Promise<通信の結果<取り消しとやり直しの返事>>,
        項目が無いときの文: string,
    ): Promise<void> {
        const タブ = this.送れるタブ()
        if (タブ === null) return
        if (!(await this.待った後も選んでいるか(タブ))) return
        const 結果 = await 呼ぶ(タブ.基準())
        if (結果.種類 !== '成功') {
            await this.失敗の扱い.扱う(タブ, 操作, 結果)
            return
        }
        タブ.保存済みかを写す(結果.値.基準, 結果.値.保存済みか)
        if (結果.値.結果 === '項目が無い') {
            this.モデル.知らせる(項目が無いときの文)
            return
        }
        await this.同期係.取得し直す(タブ)
    }

    // 送っている途中の送信が終わるのを待つ。待つ間に別のタブを選んだら送らない(戻ったときに、押したときに見ていなかった変更へ効くため)。
    private async 待った後も選んでいるか(タブ: ファイルタブ): Promise<boolean> {
        await タブ.送信中.全部が終わるまで待つ()
        if (this.モデル.タブ.選んでいるタブ() === タブ) return true
        this.モデル.知らせる(`「${タブ.名前()}」への操作は、待つ間に別のタブを選んだため送らなかった`)
        return false
    }

    private 送れるタブ(): ファイルタブ | null {
        const タブ = this.モデル.タブ.選んでいるタブ()
        if (タブ === null) return null
        if (this.モデル.接続の状態() !== '接続している') {
            this.モデル.知らせる('切れているため、送れなかった。つながってから操作する')
            return null
        }
        return タブ
    }
}
