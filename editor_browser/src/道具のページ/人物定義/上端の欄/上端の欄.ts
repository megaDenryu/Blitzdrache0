import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { キャラのIDの欄 } from './キャラのIDの欄.ts'
import { 重複の印 } from './重複の印.ts'
import { 配置への載り方の印 } from './配置への載り方の印.ts'
import { 上端の欄のクラス, 名前とIDの行のクラス, 名前の表示のクラス } from './style.css.ts'

// 上端の欄とは、エディタ領域の上端に固定して出す、いま編集している人物の名前・キャラのID・配置の印・重複の印の欄のことである。
// 名前は読むだけである。名前を書き換えるのは「人物」の表示の名前の欄だけであり、ここは最後に映した素データの名前を出す。
export class 上端の欄 extends DivC {
    private readonly 名前 = new 文のラベル({ class: 名前の表示のクラス })
    private readonly キャラのIDの欄 = new キャラのIDの欄()
    private readonly 配置の印 = new 配置への載り方の印()
    private readonly 重複の印: 重複の印

    constructor(状態: 人物定義のページの状態) {
        super({ class: 上端の欄のクラス })
        this.重複の印 = new 重複の印(状態)
        this.childs([div({ class: 名前とIDの行のクラス }).childs([this.名前, this.キャラのIDの欄]), this.配置の印, this.重複の印])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.名前.文を置く(素データ.見出し.名前)
        this.キャラのIDの欄.映す(素データ.見出し.識別子)
        this.配置の印.映す(素データ.配置への載り方)
        this.重複の印.映す(素データ.同じ識別子のファイルlist)
    }
}
