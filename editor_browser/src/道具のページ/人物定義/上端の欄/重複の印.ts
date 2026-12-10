import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { キャラのIDを発行する } from './キャラのIDを発行する.ts'
import { ファイルの列のクラス, 重複の印のクラス, 重複の見出しのクラス } from './style.css.ts'

const 説明の文 =
    '同じ キャラのID のファイルが2つ以上あると、そのままでは、人物のフォルダーの読み込み(`check-people` とベイク)がエラーになる。ファイルをコピーしたときに起こる。このファイルの キャラのID を新しく振ると解消できる'

// 重複の印とは、同じ キャラのID を持つファイルが2件以上あるときだけ、その旨とファイルのListと、新しい ID を振るボタンを出す印のことである。
// ファイルのListは、保存してあれば開いているファイル自身も含む。2件以上のときだけ出すのは、1件(自分だけ)は重複でないためである。
export class 重複の印 extends DivC {
    private readonly 見出し = new 文のラベル({ class: 重複の見出しのクラス })
    private readonly ファイルの列 = div({ class: ファイルの列のクラス })
    private ファイルの指紋 = ''

    constructor(状態: 人物定義のページの状態) {
        super({ class: 重複の印のクラス })
        const 振り直すボタン = new 押せるボタン('新しい ID を振る').onClick(() =>
            状態.操作を渡す({ 領域: '見出し', 種類: 'キャラのIDを振り直す', 新しい識別子: キャラのIDを発行する() }),
        )
        this.childs([this.見出し, div({ text: 説明の文 }), this.ファイルの列, 振り直すボタン])
        this.toggleAttribute('hidden', true, '')
    }

    映す(ファイルList: readonly string[]): void {
        const 重複している = ファイルList.length >= 2
        this.toggleAttribute('hidden', !重複している, '')
        if (!重複している) return
        this.見出し.文を置く(`同じ キャラのID のファイルが${ファイルList.length}件ある`)
        const 指紋 = JSON.stringify(ファイルList)
        if (指紋 === this.ファイルの指紋) return
        this.ファイルの指紋 = 指紋
        this.ファイルの列.clearChildren().childs(ファイルList.map((ファイル) => div({ text: ファイル })))
    }
}
