import { DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'

// 人物の欄とは、「人物」の表示で、見出し・プロフィール・つながりを書く欄のことである。
export class 人物の欄 extends DivC {
    constructor(private readonly 状態: 人物定義のページの状態) {
        super()
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.setAttribute('data-scene-count', String(素データ.場面list.length))
    }

    // 名前の欄へ入力位置を置けたか。
    名前の欄へ入力位置を置く(): boolean {
        return false
    }
}
