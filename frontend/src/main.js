import "./styles.css";

import { WebViewer } from "@rerun-io/web-viewer";

const address = import.meta.env.VITE_BC_SERVER_ADDR;
const port = import.meta.env.VITE_BC_SERVER_PORT;

const rerun_url = `rerun://${address}:${port}`;
// const command_url = `ws://${address}:${port}/command`;

const viewerElement = document.getElementById("app");

/** @type {WebSocket | null} */
// let command_socket = null;

const mic_button = document.getElementById("microphone");
const mic_failure = document.getElementById("mic-failure");
const expand_controls = document.getElementById("expand_controls");
const controls = document.getElementById("controls");
const close_controls = document.getElementById("close_controls");

async function main() {
    const viewer = new WebViewer();
    await viewer.start(rerun_url, viewerElement, {
        width: "100%",
        height: "100%",
        hide_welcome_screen: true,
    });
    // command_socket = new WebSocket(command_url);
    // command_socket.onerror = () => alert("command websocket failed");
}

// expand_controls.addEventListener("click", async () => {
//     console.log("opening controls");
//     expand_controls.classList.add("hidden");
//     expand_controls.classList.remove("flex");
//
//     controls.classList.remove("hidden");
//     controls.classList.add("flex");
// });
//
// close_controls.addEventListener("click", async () => {
//     console.log("closing controls");
//     controls.classList.add("hidden");
//     controls.classList.remove("flex");
//
//     expand_controls.classList.remove("hidden");
//     expand_controls.classList.add("flex");
//     // TODO: add cleanup here
// });
//
// mic_button.addEventListener("click", async () => {
//     if (command_socket == null) {
//         alert("command websocket not initialised yet");
//         return;
//     }
//     if (command_socket.readyState !== WebSocket.OPEN) {
//         command_socket = new WebSocket(command_url);
//         alert("command websocket not initialised yet, trying to reconnect");
//         return;
//     }
//
//     const stream = await navigator.mediaDevices
//         .getUserMedia({ audio: true })
//         .catch(() => {
//             mic_failure.classList.add("visible");
//         });
//
//     const audioContext = new AudioContext();
//     await audioContext.audioWorklet.addModule(
//         new URL("./audio.js", import.meta.url),
//     );
//
//     const source = audioContext.createMediaStreamSource(stream);
//     const workletNode = new AudioWorkletNode(
//         audioContext,
//         "microphone-processor",
//     );
//
//     source.connect(workletNode);
//     workletNode.port.onmessage = (event) => {
//         console.log("got message");
//         command_socket.send(event.data);
//     };
// });
//
// main();
