
const worldSelect = document.getElementById("world-select");
const worldInput = document.getElementById("world-input");
const createWorldForm = document.getElementById("create-world-form");
const greetingSelect = document.getElementById("greeting-select");
const greetingInput = document.getElementById("greeting-input");
const createGreetingForm = document.getElementById("create-greeting-form");
const greetingWorld = document.getElementById("greeting-world");
const message = document.getElementById("message");

const WORLDS_API_URL = "/api/worlds";
const GREETINGS_API_URL = "/api/greetings";

// Update the displayed greeting.
function updateDispayedText() {
    const selectedWorld = worldSelect.selectedOptions[0];
    const selectedGreeting = greetingSelect.selectedOptions[0];

    if (selectedGreeting && selectedGreeting.value !== "") {
        greetingWorld.textContent = `${selectedGreeting.textContent}, `;
    } else {
        greetingWorld.textContent = "Hello, ";
    }
    if (selectedWorld && selectedWorld.value !== "") {
        greetingWorld.textContent = greetingWorld.textContent + `${selectedWorld.textContent}!`;
    } else {
        greetingWorld.textContent = greetingWorld.textContent + "World!";
    }
}

// --- About Greetings

// Retrieve all available worlds.
async function loadGreetings() {
    try {
        const response = await fetch(GREETINGS_API_URL);

        if (!response.ok) {
            const error = await response.json();
            throw new Error(error.message || "Unable to retrieve greetings.");
        }

        const greetings = await response.json();

        greetingSelect.replaceChildren();

        greetings.forEach(greeting => {
            const option = document.createElement("option");

            option.value = greeting.id;
            option.textContent = greeting.text;

            greetingSelect.appendChild(option);
        });

        updateDispayedText();

    } catch (error) {
        message.textContent = error.message;
    }
}

// Handle greeting selection.
greetingSelect.addEventListener("change", () => {
    updateDispayedText();
});

// Create a new greeting.
createGreetingForm.addEventListener("submit", async (event) => {
    event.preventDefault();

    const text = greetingInput.value.trim();

    if (!text) {
        return;
    }

    try {
        const response = await fetch(GREETINGS_API_URL, {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({ text })
        });

        if (!response.ok) {
            const error = await response.json();
            throw new Error(error.message || "Unable to create greetings.");
        }

        const greeting = await response.json();

        // Add the newly created greeting to the selection.
        const option = document.createElement("option");

        option.value = greeting.id;
        option.textContent = greeting.text;

        greetingSelect.appendChild(option);

        // Automatically select the new greeting.
        greetingSelect.value = greeting.id;

        updateDispayedText();

        greetingInput.value = "";
        message.textContent = "";

    } catch (error) {
        message.textContent = error.message;
    }
});

// --- About Worlds

// Retrieve all available worlds.
async function loadWorlds() {
    try {
        const response = await fetch(WORLDS_API_URL);

        if (!response.ok) {
            const error = await response.json();
            throw new Error(error.message || "Unable to retrieve worlds.");
        }

        const worlds = await response.json();

        worldSelect.replaceChildren();

        worlds.forEach(world => {
            const option = document.createElement("option");

            option.value = world.id;
            option.textContent = world.text;

            worldSelect.appendChild(option);
        });

        updateDispayedText();

    } catch (error) {
        message.textContent = error.message;
    }
}

// Handle world selection.
worldSelect.addEventListener("change", () => {
    updateDispayedText();
});

// Create a new world.
createWorldForm.addEventListener("submit", async (event) => {
    event.preventDefault();

    const text = worldInput.value.trim();

    if (!text) {
        return;
    }

    try {
        const response = await fetch(WORLDS_API_URL, {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({ text })
        });

        if (!response.ok) {
            const error = await response.json();
            throw new Error(error.message || "Unable to create world.");
        }

        const world = await response.json();

        // Add the newly created world to the selection.
        const option = document.createElement("option");

        option.value = world.id;
        option.textContent = world.text;

        worldSelect.appendChild(option);

        // Automatically select the new world.
        worldSelect.value = world.id;

        updateDispayedText();

        worldInput.value = "";
        message.textContent = "";

    } catch (error) {
        message.textContent = error.message;
    }
});

// Initial application loading.
loadWorlds();
loadGreetings();
