# Japan Post API Proxy

This is a Rust application that acts as a proxy for the Japan Post API, handling token management and providing a simplified interface.

## Setup and Running

### Prerequisites

Before running the application, ensure you have the following installed:

*   **Rust:** Follow the instructions on the [official Rust website](https://www.rust-lang.org/tools/install).
*   **Podman (recommended) or Docker:** For containerized deployment.

### Environment Variables

Create a `.env` file in the root directory of the project with the following environment variables:

```dotenv
CLIENT_ID="your_japan_post_api_client_id"
SECRET_KEY="your_japan_post_api_secret_key"
SOURCE_IP="your_source_ip_address"
APP_PORT=3000
```

*   `CLIENT_ID`: Your Japan Post API client ID.
*   `SECRET_KEY`: Your Japan Post API secret key.
*   `SOURCE_IP`: The source IP address to be sent in the `x-forwarded-for` header for API requests.
*   `APP_PORT`: The port number for the application to listen on (default: 3000).

### Running Locally (without containerization)

1.  **Build the application:**

    ```bash
    cargo build --release
    ```

2.  **Run the application:**

    ```bash
    cargo run --release
    ```

    The application will listen on `http://0.0.0.0:3000`.

### Running in a Container (with Podman or Docker)

1.  **Build the container image:**

    ```bash
    podman build -t japanpost_proxy .
    # or for Docker:
    # docker build -t japanpost_proxy .
    ```

2.  **Run the container:**

    ```bash
    podman run -p 3000:3000 --env-file ./.env japanpost_proxy
    # or for Docker:
    # docker run -p 3000:3000 --env-file ./.env japanpost_proxy
    ```

    This will map port `3000` from the container to port `3000` on your host machine. The application will be accessible at `http://localhost:3000`. You can change the port by setting the `APP_PORT` environment variable and updating the port mapping.

## API Endpoints

*   **GET /search/:postal_code**
    Searches for address information by postal code.

*   **POST /addresszip**
    Searches for ZIP code by address details (request body required).

## Proxy Behavior

This application acts as a pass-through proxy for the Japan Post API. It handles the authentication and token management, and then forwards the request to the appropriate Japan Post API endpoint. The JSON response from the Japan Post API is returned directly to the client without any modifications.

This approach ensures that if the Japan Post API updates its response with new fields or changes, the client will receive the original, unmodified response.

