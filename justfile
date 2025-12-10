codegen:
    #!/usr/bin/env bash
    # Check if there is installed openapi-generator-cli
    openapi-generator-cli version
    if [ $? -ne 0 ]; then
        echo "openapi-generator-cli is required. Install it then rerun \`just codegen\`"
        exit 1
    fi

    mkdir -p clients/eudic-api
    npx openapi-generator-cli generate \
        -i openapi/openapi.yaml \
        -g rust \
        --additional-properties=packageName=eudic-api,packageVersion=0.1.0 \
        -o clients/eudic-api
    cd clients/eudic-api && cargo fmt
