import definePlugin from "@utils/types";
import { Activity } from "@vencord/discord-types";
import { ActivityFlags, ActivityStatusDisplayType, ActivityType } from "@vencord/discord-types/enums";
import { ApplicationAssetUtils, FluxDispatcher } from "@webpack/common";

let currentAlbum = "";
let currentTrack = "";
let activeActivity = false;

const APP_ID = "1293867128937123";
const LISTENING_UPDATE: number = 5000;
const MILLISECOND: number = 1000;

class ServerResponse {
    artist!: string;
    title!: string;
    album!: string;
    albumArt!: string;
    songUrl!: string;
    source!: string;
    isPlaying!: boolean;
    currentTimecode: number | null | undefined;
    totalDuration!: number;
}

async function getImageAsset(asset: string): Promise<string> {
    return (await ApplicationAssetUtils.fetchAssetIds(APP_ID, [asset]))[0];
}

async function setActivity(response: ServerResponse) {
    const activity: Activity = {
        application_id: APP_ID,
        name: response.source,
        details: response.title,
        state: response.artist,
        status_display_type: ActivityStatusDisplayType.DETAILS,
        timestamps: { start: Date.now() - ((response.currentTimecode || 0) * MILLISECOND), end: Date.now() + ((response.totalDuration * MILLISECOND) - ((response.currentTimecode || 0) * MILLISECOND)) },

        assets: {
            large_url: response.songUrl,
            large_text: response.album,
            large_image: await getImageAsset(response.albumArt),
        },

        type: ActivityType.LISTENING,
        flags: ActivityFlags.INSTANCE
    };

    console.log("Dispatching");

    activeActivity = true;

    FluxDispatcher.dispatch({
        type: "LOCAL_ACTIVITY_UPDATE",
        activity,
        socketId: "ListenNow"
    });
}

function clearActivity() {
    activeActivity = false;

    FluxDispatcher.dispatch({
        type: "LOCAL_ACTIVITY_UPDATE",
        socketId: "ListenNow"
    });
}

export default definePlugin({
    name: "ListenNow",
    description: "Discord (Equicord Variant) extension for ListenNow",
    authors: [{
        name: "James12Harushi",
        id: 330591949348143105n
    }],

    // Should set when title or album changes [x]
    // Should set when timecode is not null   [x]
    // Should ignore while nothing changes    [x]
    // Should clear when paused               [x]
    // Should clear when error                [x]
    async updaterFunction() {
        let response = await fetch("http://localhost:3001/discord/player");
        if (response.status != 200) {
            console.error(await response.body);
            clearActivity();
            return;
        }

        let serverResponse: ServerResponse = await response.json();

        if (serverResponse.album != currentAlbum || serverResponse.title != currentTrack) {
            currentAlbum = serverResponse.album;
            currentTrack = serverResponse.title;
            setActivity(serverResponse);
            return;
        }

        if (!serverResponse.isPlaying && activeActivity) {
            clearActivity();
            return;
        } else if (serverResponse.isPlaying && !activeActivity) {
            setActivity(serverResponse);
            return;
        }

        if (serverResponse.currentTimecode) {
            setActivity(serverResponse);
        }
    },

    start() {
        setInterval(this.updaterFunction, LISTENING_UPDATE);
    },

    async stop() {
        FluxDispatcher.dispatch({
            type: "LOCAL_ACTIVITY_UPDATE",
            activity: null,
            socketId: "ListenNow"
        });
    }
});
