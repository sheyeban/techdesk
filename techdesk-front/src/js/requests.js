import { API_URL, getUserId } from "./main.js";

let userId = getUserId();
let roleId = Number(localStorage.getItem("role_id"));

if (!userId) {
    window.location.href = "index.html";
}

let filterBtns = document.querySelectorAll(".filter_btn");
let prioritySelect = document.querySelector(".priority_select");
let listArea = document.querySelector(".list_area");

let allRequests = [];
let activeBtnFilter = "all";

async function loadRequests() {
    let response = await fetch(API_URL + "/requests");
    if (response.ok) {
        let data = await response.json();

        if (roleId === 2) {
            allRequests = data;
        } else {
            allRequests = data.filter(req => req.user_id === userId);
        }

        applyFilters();
    }
}

function renderRequests(items) {
    if (!listArea) return;
    listArea.innerHTML = "";

    let detailsPage = roleId === 2 ? "request_details_admin.html" : "request_details_user.html";

    for (let req of items) {
        listArea.insertAdjacentHTML("beforeend", `
            <a href="${detailsPage}?id=${req.id}" class="table_row">
                <p class="col_id">#${req.id}</p>
                <p class="col_title">${req.title}</p>
                <p class="col_priority">${req.priority}</p>
                <p class="col_status">${req.status}</p>
            </a>
        `);
    }
}

function applyFilters() {
    let selectedPriority = prioritySelect ? prioritySelect.value : "";

    let filtered = allRequests.filter(req => {
        let matchBtn = activeBtnFilter === "all" || (req.status || "").toLowerCase() === activeBtnFilter;
        let matchPriority = !selectedPriority || selectedPriority === "all" || req.priority === selectedPriority;
        return matchBtn && matchPriority;
    });

    renderRequests(filtered);
}

for (let btn of filterBtns) {
    btn.addEventListener("click", () => {
        for (let b of filterBtns) {
            b.classList.remove("filter_active");
        }
        btn.classList.add("filter_active");

        activeBtnFilter = btn.textContent.trim().toLowerCase();
        applyFilters();
    });
}

if (prioritySelect) {
    prioritySelect.addEventListener("change", applyFilters);
}

loadRequests();