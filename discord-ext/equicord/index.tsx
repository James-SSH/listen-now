import definePlugin from "@utils/types";
import { Activity } from "@vencord/discord-types";
import { ActivityFlags, ActivityStatusDisplayType, ActivityType } from "@vencord/discord-types/enums";
import { FluxDispatcher } from "@webpack/common";

let timer;

class ServerResponse {
    artist!: string;
    title!: string;
    album!: string;
    current_timecode!: number;
    new_total_duration!: number;
}

function setActivity(response: ServerResponse) {
    const activity: Activity = {
        // application_id: "1108588077900898414",
        name: "Listen Now",
        details: response.title,
        state: response.artist,
        status_display_type: ActivityStatusDisplayType.DETAILS,
        timestamps: { start: response.current_timecode },

        type: ActivityType.LISTENING,
        flags: ActivityFlags.INSTANCE
    };

    console.log("Dispatching");

    FluxDispatcher.dispatch({
        type: "LOCAL_ACTIVITY_UPDATE",
        activity,
        socketId: "ListenNow"
    });
}

function clearActivity() {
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

    // Should set when title or album changes
    // Should set when timecode is not null
    // Should ignore while nothing changes
    // Should clear when paused
    // Should clear when error

    async start() {
        timer = setInterval(async () => {
            let response = await fetch("http://localhost:3001/discord/player");
            if (response.status != 200) {
                console.error(await response.body);
                clearActivity();
            }

            let serverResponse: ServerResponse = await response.json();
            setActivity(serverResponse);
        }, 5000);
    },

    async stop() {
        clearInterval(timer);
        timer = null;
        FluxDispatcher.dispatch({
            type: "LOCAL_ACTIVITY_UPDATE",
            activity: null,
            socketId: "ListenNow"
        });
    }
});
