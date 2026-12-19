/**
 * @name ListenNow
 * @author James-SSH
 * @description Discord Extension for Listen Now
 * @version 0.0.1
 * @website https://github.com/James-SSH/listen-now
 * @source https://github.com/James-SSH/listen-now/tree/main/discord-ext/ListenNowDiscord.plugin.js
 */

let timer;

module.exports = class ListenNowDiscordPlugin {
    constructor(meta) {
        // Preload
    }

    start() {
        // When enabled
        timer = setTimeout(() => {
            fetch("http://localhost:3001/discord/player_state").then(r => r.json().then((jR => setActivity(jR))))
        }, 1000)
    }

    stop() {
        // When disabled
        timer = null
    }
}

function setActivity(serverResponse) {
    console.info(serverResponse)
}