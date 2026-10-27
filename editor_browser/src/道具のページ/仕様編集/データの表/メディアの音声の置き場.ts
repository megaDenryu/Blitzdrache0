import { audio, DivC } from 'sengen-ui'
import type { メディア種別 } from '../編集モデル/メディア種別.ts'
import { 音声のクラス } from './style.css.ts'

// メディアの音声の置き場とは、音声のメディアのセルで、値の URL の音声を再生する操作を出す所のことである。音声以外のときは空にする。
export class メディアの音声の置き場 extends DivC {
    private 値の今 = ''

    映す(種別: メディア種別, 値: string): void {
        const 見せる値 = 種別 === 'audio' ? 値 : ''
        if (見せる値 === this.値の今) return
        this.値の今 = 見せる値
        this.clearChildren()
        if (見せる値 !== '') this.child(audio({ src: 見せる値, controls: true, class: 音声のクラス }))
    }
}
