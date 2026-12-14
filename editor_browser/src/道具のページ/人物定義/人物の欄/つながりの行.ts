import { div, DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { つながりの相手の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 見出し付きの一行欄 } from '../文字の欄/見出し付きの一行欄.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 操作の行のクラス, 行の名前のクラス, 行の枠のクラス, 行の見出しのクラス, 説明のクラス } from './style.css.ts'

const 相手の名前が一覧に無いときの文 = '(人物の一覧に無い)'

// つながりの行とは、つながりの相手1人の、今の名前と、名前の控えと関係を書く欄と、動かす・消すボタンを組んだ部品のことである。
// 相手は位置(番号)で指し、行は作られたときの番号の相手を映す。今の名前は、人物の一覧から決まった値をそのまま出す(一覧に無いときはそう出す)。
// 名前の控えと関係は文字の欄であり、確定で送る。動かす・消すボタンは、位置がずれる操作を渡す。
export class つながりの行 extends DivC {
    private readonly 名前の控えの変更先: 文字の欄の変更先
    private readonly 関係の変更先: 文字の欄の変更先
    private readonly 見出し = span({ class: 行の名前のクラス })
    private readonly 識別子の表示 = div({ class: 説明のクラス })
    private readonly 名前の控えの欄: 見出し付きの一行欄
    private readonly 関係の欄: 見出し付きの複数行欄
    private readonly 上へボタン: 押せるボタン
    private readonly 下へボタン: 押せるボタン

    constructor(
        private readonly 番号: number,
        状態: 人物定義のページの状態,
    ) {
        super({ class: 行の枠のクラス })
        this.名前の控えの変更先 = { 種類: 'つながりの名前の控え', 番号 }
        this.関係の変更先 = { 種類: 'つながりの関係', 番号 }
        this.名前の控えの欄 = new 見出し付きの一行欄(状態, '名前の控え', '書く人が読むための控え(1行)。省いてよい')
        this.関係の欄 = new 見出し付きの複数行欄(状態, '関係', '相手との関係の文。省いてよい')
        this.上へボタン = new 押せるボタン('上へ').onClick(() => 状態.操作を渡す({ 領域: 'つながり', 種類: '相手を動かす', 番号, 先の番号: 番号 - 1 }))
        this.下へボタン = new 押せるボタン('下へ').onClick(() => 状態.操作を渡す({ 領域: 'つながり', 種類: '相手を動かす', 番号, 先の番号: 番号 + 1 }))
        const 消すボタン = new 押せるボタン('消す').onClick(() => 状態.操作を渡す({ 領域: 'つながり', 種類: '相手を消す', 番号 }))
        this.見出し.setTextContent(`${番号 + 1}`)
        this.childs([
            div({ class: 行の見出しのクラス }).child(this.見出し),
            this.識別子の表示,
            this.名前の控えの欄,
            this.関係の欄,
            div({ class: 操作の行のクラス }).childs([this.上へボタン, this.下へボタン, 消すボタン]),
        ])
    }

    映す(相手: つながりの相手の表示用の素データ, 件数: number): void {
        this.見出し.setTextContent(`${this.番号 + 1}. ${相手.今の名前 ?? 相手の名前が一覧に無いときの文}`)
        this.識別子の表示.setTextContent(`キャラのID: ${相手.識別子}`)
        this.名前の控えの欄.映す(this.名前の控えの変更先)
        this.関係の欄.映す(this.関係の変更先)
        this.上へボタン.使えるかを設定する(this.番号 > 0)
        this.下へボタン.使えるかを設定する(this.番号 < 件数 - 1)
    }
}
