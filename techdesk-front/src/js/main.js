export let API_URL = "http://127.0.0.1:3000";

export function getUserId() {
    return Number(localStorage.getItem("user_id"));
}

let loginBtn = document.querySelector(".log_in");

if (loginBtn) {
    loginBtn.addEventListener("click", async () => {
        let login = document.querySelector(".login").value.trim();
        let password = document.querySelector(".password").value.trim();

        if (!login || !password) {
            alert("Enter login and password");
            return;
        }

        let response = await fetch(API_URL + "/log_in", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                login: login,
                password: password
            })
        });

        if (response.ok) {
            let user = await response.json();
            localStorage.setItem("user_id", user.id);
            localStorage.setItem("role_id", user.role_id);
            localStorage.setItem("login", user.login);
            window.location.href = "dashboard.html";
        } else {
            alert("Wrong login or password");
        }
    });
}