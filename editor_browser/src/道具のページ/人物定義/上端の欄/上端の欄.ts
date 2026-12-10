import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'

// 上端の欄とは、エディタ領域の上端に固定して出す、名前・キャラのID・印の欄のことである。
// 今は、素データを映す口の形だけを持ち、画面には何も出さない(印の属性だけを付ける)。
export class 上端の欄 extends DivC {
    constructor(private readonly 状態: 人物定義のページの状態) {
        super()
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.setAttribute('data-scene-count', String(素データ.場面list.length))
    }
}
