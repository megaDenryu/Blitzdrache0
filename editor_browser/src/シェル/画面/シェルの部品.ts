import type { 編集ファイルの窓口 } from '../道具のページの契約/index.ts'
import { エクスプローラー } from '../エクスプローラー/エクスプローラー.ts'
import type { 文書タブ } from '../モデル/文書タブ.ts'
import { 引き出し } from '../引き出し/引き出し.ts'
import { 接続の帯 } from '../接続の帯/接続の帯.ts'
import { 操作の帯 } from '../操作の帯/操作の帯.ts'
import { 文書タブの帯 } from '../文書タブの帯/文書タブの帯.ts'
import { 文書の領域 } from '../文書の領域/文書の領域.ts'
import { 知らせの帯 } from '../知らせの帯/知らせの帯.ts'
import { 文書名の表示 } from './文書名の表示.ts'

// シェルの部品とは、画面の幅の区分が変わっても作り直さず、区分ごとの組み立てで置き場所だけを変える、シェルの画面の部品の一式のことである。
// 部品を作り直さないため、新しく作るフォームの打ちかけや、押している途中の状態が、区分をまたいで残る。
export class シェルの部品 {
    private constructor(
        readonly 接続の帯: 接続の帯,
        readonly 知らせの帯: 知らせの帯,
        readonly エクスプローラー: エクスプローラー,
        readonly 文書タブの帯: 文書タブの帯,
        readonly 操作の帯: 操作の帯,
        readonly 文書名の表示: 文書名の表示,
        readonly 文書の領域: 文書の領域,
        readonly 引き出し: 引き出し,
    ) {}

    static 作る(窓口を作る: (タブ: 文書タブ) => 編集ファイルの窓口): シェルの部品 {
        return new シェルの部品(
            new 接続の帯(),
            new 知らせの帯(),
            new エクスプローラー(),
            new 文書タブの帯(),
            new 操作の帯(),
            new 文書名の表示(),
            new 文書の領域(窓口を作る),
            new 引き出し(),
        )
    }
}
