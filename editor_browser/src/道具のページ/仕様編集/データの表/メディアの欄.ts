import { DivC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 欄の指定 } from '../文字の欄/欄の指定.ts'
import { 文字の欄 } from '../文字の欄/文字の欄.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { メディア種別 } from '../編集モデル/メディア種別.ts'
import { メディアの音声置き場 } from './メディアの音声置き場.ts'
import { メディアの見本, type Iメディアの見本の受け手 } from './メディアの見本.ts'
import { メディアの欄のクラス } from './style.css.ts'

// メディアの欄とは、画像・動画・音声のセル1つのことである。見本(押すと拡大・落とすと値になる)・URL の入力欄・音声の再生を並べる。
// 見本は確定した値(最後に映したファイルの値)を見せ、打っている途中の URL は見せない(途中の URL を読み込んで失敗するのを避けるため)。
export class メディアの欄 extends DivC implements Iメディアの見本の受け手 {
    private readonly 見本: メディアの見本
    private readonly 入力: 文字の欄
    private readonly 音声 = new メディアの音声置き場()
    private 値の今 = ''

    constructor(
        状態: 仕様編集のページの状態,
        private readonly 操作: 仕様編集の操作係,
        private readonly 種別: メディア種別,
    ) {
        super({ class: メディアの欄のクラス })
        this.見本 = new メディアの見本(this)
        this.入力 = new 文字の欄(状態, 'URL か、ファイルを落とす')
        this.childs([this.見本, this.入力, this.音声])
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        this.値の今 = 欄.値を読む(ファイル)
        this.見本.映す(this.種別, this.値の今)
        this.音声.映す(this.種別, this.値の今)
        this.入力.映す(欄, ファイル)
    }

    落とされた(値: string): void {
        this.入力.落とされた値を確定する(値)
    }

    拡大を求められた(): void {
        if (this.値の今 !== '') this.操作.メディアを拡大する(this.種別, this.値の今)
    }
}
