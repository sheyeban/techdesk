import { API_URL, getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let params = new URLSearchParams(window.location.search);
let eqId = params.get("id");

let invInput = document.querySelector(".eq_inv");
let typeInput = document.querySelector(".eq_type");
let modelInput = document.querySelector(".eq_model");
let roomInput = document.querySelector(".eq_room");
let responsibleInput = document.querySelector(".eq_resp");
let statusInput = document.querySelector(".eq_status");
let saveBtn = document.querySelector(".btn_save");

async function loadItem() {
    if (!eqId) return;

    let response = await fetch(API_URL + "/equipment/" + eqId);
    if (response.ok) {
        let item = await response.json();
        if (invInput) invInput.value = item.inv_number || item.inv || "";
        if (typeInput) typeInput.value = item.eq_type || item.type || "";
        if (modelInput) modelInput.value = item.model || "";
        if (roomInput) roomInput.value = item.room || "";
        if (responsibleInput) responsibleInput.value = item.responsible || "";
        if (statusInput) statusInput.value = item.status || "";
    }
}

if (saveBtn) {
    saveBtn.addEventListener("click", async () => {
        let data = {
            inv_number: invInput ? invInput.value.trim() : "",
            eq_type: typeInput ? typeInput.value.trim() : "",
            model: modelInput ? modelInput.value.trim() : "",
            room: roomInput ? roomInput.value.trim() : "",
            responsible: responsibleInput ? responsibleInput.value.trim() : "",
            status: statusInput ? statusInput.value : ""
        };

        let url = eqId ? API_URL + "/equipment/" + eqId : API_URL + "/equipment";
        let method = eqId ? "PUT" : "POST";

        let response = await fetch(url, {
            method: method,
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify(data)
        });

        if (response.ok) {
            window.location.href = "equipment.html";
        } else {
            alert("Error saving equipment");
        }
    });
}

loadItem();