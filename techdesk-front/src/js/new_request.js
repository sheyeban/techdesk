import { API_URL, getUserId } from "./main.js";

let userId = getUserId();
if (!userId) {
    window.location.href = "index.html";
}

let selects = document.querySelectorAll("select");
let inputs = document.querySelectorAll("input");
let eqField = selects[0] || inputs[1];
let priorityField = selects[1] || inputs[2];

let titleInput = document.querySelector(".req_title") || inputs[0];
let descInput = document.querySelector("textarea");
let submitBtn = document.querySelector(".btn_submit") || document.querySelector("button");

async function loadEquipmentOptions() {
    if (!eqField || eqField.tagName !== "SELECT") return;

    let response = await fetch(API_URL + "/equipment");
    if (response.ok) {
        let items = await response.json();
        eqField.innerHTML = "";

        for (let item of items) {
            eqField.insertAdjacentHTML("beforeend", `
                <option value="${item.id}">${item.inv_number || item.inv} — ${item.eq_type || item.type}</option>
            `);
        }
    }
}

if (submitBtn) {
    submitBtn.addEventListener("click", async () => {
        let title = titleInput ? titleInput.value.trim() : "";
        let description = descInput ? descInput.value.trim() : "";
        let equipmentId = eqField ? Number(eqField.value) || null : null;
        let priority = priorityField ? priorityField.value.trim() || "Normal" : "Normal";

        if (!title) {
            alert("Enter request title");
            return;
        }

        let response = await fetch(API_URL + "/requests", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                user_id: userId,
                equipment_id: equipmentId,
                title: title,
                description: description,
                priority: priority,
                status: "New"
            })
        });

        if (response.ok) {
            alert("Request created!");
            window.location.href = "requests.html";
        } else {
            alert("Error creating request");
        }
    });
}

loadEquipmentOptions();