import { API_URL, getUserId } from "./main.js";

let userId = getUserId();
let roleId = Number(localStorage.getItem("role_id"));

if (!userId) {
    window.location.href = "index.html";
}

async function loadDashboard() {
    let eqRes = await fetch(API_URL + "/equipment");
    let reqRes = await fetch(API_URL + "/requests");

    let eqCount = 0;
    let totalReq = 0;
    let activeReq = 0;
    let doneReq = 0;

    if (eqRes.ok) {
        let equipment = await eqRes.json();
        eqCount = equipment.length;
    }

    if (reqRes.ok) {
        let allRequests = await reqRes.json();
        let myRequests = roleId === 2 ? allRequests : allRequests.filter(r => r.user_id === userId);

        totalReq = myRequests.length;
        doneReq = myRequests.filter(r => (r.status || "").toLowerCase() === "done").length;
        activeReq = totalReq - doneReq;
    }

    let stats = document.querySelectorAll(".stat_value");

    if (stats[0]) stats[0].textContent = eqCount;
    if (stats[1]) stats[1].textContent = totalReq;
    if (stats[2]) stats[2].textContent = activeReq;
    if (stats[3]) stats[3].textContent = doneReq;
}

loadDashboard();