import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 会話の種類の素データKind } from '../../../生成/人物定義.ts'
import type { 会話の行の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { 見出し付きの一行欄 } from '../文字の欄/見出し付きの一行欄.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import type { 会話の列の内容 } from './会話の列の内容.ts'
import { 声の印 } from './声の印.ts'
import { 話者の候補欄 } from './話者の候補欄.ts'
import { 行の欄のクラス, 行の見出しのクラス, 行の名前のクラス, 話者の欄の枠のクラス, 話者の行のクラス } from './style.css.ts'

// 会話の行の欄とは、会話の行1つの、声の印・話者・文・上へ動かす・下へ動かす・消すを組んだ部品のことである。
// 行は識別子を持たず、会話の中の位置(0から)で指す。この部品は同じ位置の行を映し続け、位置を持つ変更先とコマンドは、最後に映した内容から組む。
export class 会話の行の欄 extends DivC {
    private 内容: 会話の列の内容 | undefined
    private readonly 行の名前 = new 文のラベル({ class: 行の名前のクラス })
    private readonly 声の印 = new 声の印()
    private readonly 話者欄: 見出し付きの一行欄
    private readonly 候補欄: 話者の候補欄
    private readonly 文欄: 見出し付きの複数行欄
    private readonly 上へボタン: 押せるボタン
    private readonly 下へボタン: 押せるボタン

    constructor(
        private readonly 状態: 人物定義のページの状態,
        private readonly 会話の種類: 会話の種類の素データKind,
        private readonly 行: number,
    ) {
        super({ class: 行の欄のクラス })
        this.話者欄 = new 見出し付きの一行欄(状態, '話者', '誰が話すか(1行)').addClass(話者の欄の枠のクラス)
        this.候補欄 = new 話者の候補欄((話者) => this.話者を選んだ(話者))
        this.文欄 = new 見出し付きの複数行欄(状態, '文', '台詞の文。改行を含んでよい')
        this.上へボタン = new 押せるボタン('上へ').onClick(() => this.動かす(this.行 - 1))
        this.下へボタン = new 押せるボタン('下へ').onClick(() => this.動かす(this.行 + 1))
        const 消すボタン = new 押せるボタン('消す').onClick(() => this.消す())
        this.childs([
            div({ class: 行の見出しのクラス }).childs([this.行の名前, this.声の印, this.上へボタン, this.下へボタン, 消すボタン]),
            div({ class: 話者の行のクラス }).childs([this.話者欄, this.候補欄]),
            this.文欄,
        ])
    }

    映す(内容: 会話の列の内容): void {
        this.内容 = 内容
        const 行 = 内容.行List[this.行]
        if (行 === undefined) return
        this.行の名前.文を置く(`${this.行 + 1}行目`)
        this.声の印.映す(行.声)
        this.話者欄.映す(this.変更先('会話の行の話者', 内容))
        this.文欄.映す(this.変更先('会話の行の文', 内容))
        this.候補欄.映す(内容.話者の候補List)
        this.上へボタン.使えるかを設定する(this.行 > 0)
        this.下へボタン.使えるかを設定する(this.行 < 内容.行List.length - 1)
    }

    private 変更先(種類: 会話の行の変更先['種類'], 内容: 会話の列の内容): 会話の行の変更先 {
        return { 種類, 場面: 内容.場面, 会話の種類: this.会話の種類, 行: this.行 }
    }

    // 候補から選んだ名前を、話者の欄の確定として送る。文字の欄と同じ送り方にするため、下書きを置いてから確定する。
    private 話者を選んだ(話者: string): void {
        if (this.内容 === undefined) return
        const 変更先 = this.変更先('会話の行の話者', this.内容)
        this.状態.下書きを置く(変更先, 話者)
        this.状態.確定する(変更先)
    }

    private 動かす(先の位置: number): void {
        if (this.内容 === undefined) return
        this.状態.操作を渡す({ 領域: '会話の行', 種類: '会話の行を動かす', 場面: this.内容.場面, 会話の種類: this.会話の種類, 行: this.行, 先の位置 })
    }

    private 消す(): void {
        if (this.内容 === undefined) return
        this.状態.操作を渡す({ 領域: '会話の行', 種類: '会話の行を消す', 場面: this.内容.場面, 会話の種類: this.会話の種類, 行: this.行 })
    }
}
