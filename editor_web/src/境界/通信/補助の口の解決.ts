import type { 楽曲 } from '../../生成/編集資源契約.ts'
import type { 楽曲ID } from '../楽曲ID.ts'
import type { 読込結果, 保存結果 } from './サーバー通信結果.ts'
import {
    楽曲を提供しない保存失敗,
    楽曲を提供しない読込失敗,
    楽曲接続か,
    type 楽曲接続,
} from './楽曲接続.ts'

// 保管庫の接続が持たないことのある補助の口(楽曲)を1つにまとめた口。
export type 補助の口 = 楽曲接続

// 口を持たない接続を包んだときに使う代替。
class 補助の口を持たない接続 implements 補助の口 {
    public 楽曲一覧を読む(): Promise<読込結果<楽曲ID[]>> {
        return Promise.resolve(楽曲を提供しない読込失敗<楽曲ID[]>())
    }

    public 楽曲を読む(): Promise<読込結果<楽曲>> {
        return Promise.resolve(楽曲を提供しない読込失敗<楽曲>())
    }

    public 楽曲を保存する(): Promise<保存結果> {
        return Promise.resolve(楽曲を提供しない保存失敗())
    }
}

export function 補助の口を解決する(内側: object): 補助の口 {
    if (楽曲接続か(内側)) {
        return 補助の口として束ねる(内側)
    }
    return new 補助の口を持たない接続()
}

function 補助の口として束ねる(内側: 楽曲接続): 補助の口 {
    return {
        楽曲一覧を読む: () => 内側.楽曲一覧を読む(),
        楽曲を読む: (楽曲ID: 楽曲ID) => 内側.楽曲を読む(楽曲ID),
        楽曲を保存する: (楽曲: 楽曲) => 内側.楽曲を保存する(楽曲),
    }
}
