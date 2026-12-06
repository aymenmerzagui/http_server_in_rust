# GET
curl http://127.0.0.1:5000/

# GET with path
curl http://127.0.0.1:5000/users

# POST
curl -X POST http://127.0.0.1:5000/users \
     -H "Content-Type: text/plain" \
     -d "Hello Rust Server"

# Verbose mode (inspect HTTP exchange)
curl -v http://127.0.0.1:5000/