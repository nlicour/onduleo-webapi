#!/usr/bin/env bash
# Crée l'infrastructure Azure pour OnduleoWebApi :
#   resource group, Azure Container Registry, Container Apps environment,
#   et la Container App avec managed identity système.
# L'ACR est atteinte via la managed identity de la Container App (rôle AcrPull),
# aucun username/password n'est passé à az containerapp.
#
# Usage :
#   ./scripts/create-infra.sh            # crée tout
#   SKIP_IMAGE=1 ./scripts/create-infra.sh  # sans build/push de l'image
#
# Prérequis : az login, et docker pour le build d'image.

set -euo pipefail

RG="${RG:-rg-onduleo}"
LOCATION="${LOCATION:-francecentral}"
ACR_NAME="${ACR_NAME:-onduleoregistry}"
ENV_NAME="${ENV_NAME:-onduleo-env}"
APP_NAME="${APP_NAME:-onduleo-api}"
IMAGE="${IMAGE:-${ACR_NAME}.azurecr.io/onduleo-api:latest}"
SQL_SERVER="${SQL_SERVER:-sql-nova-p-data}"
SQL_DB="${SQL_DB:-db-nova-p-data}"

echo "==> Resource group ${RG} (${LOCATION})"
az group create --name "$RG" --location "$LOCATION" --output none

echo "==> Azure Container Registry ${ACR_NAME}"
if ! az acr show --name "$ACR_NAME" --resource-group "$RG" --query name -o tsv 2>/dev/null | grep -q .; then
    az acr create --name "$ACR_NAME" --resource-group "$RG" --sku Basic --output none
fi

if [[ "${SKIP_IMAGE:-0}" != "1" ]]; then
    echo "==> Build et push de l'image ${IMAGE} (linux/amd64, archi d'Azure Container Apps)"
    # Le push utilise encore az acr login (compte admin de l'ACR, côté client uniquement).
    az acr login --name "$ACR_NAME" --output none
    docker buildx build --platform linux/amd64 -t "$IMAGE" --push .
fi

echo "==> Container Apps environment ${ENV_NAME}"
if ! az containerapp env show --name "$ENV_NAME" --resource-group "$RG" --query name -o tsv 2>/dev/null | grep -q .; then
    az containerapp env create --name "$ENV_NAME" --resource-group "$RG" --location "$LOCATION" --output none
fi

echo "==> Container App ${APP_NAME}"
ACR_LOGIN_SERVER=$(az acr show --name "$ACR_NAME" --resource-group "$RG" --query loginServer -o tsv)
ACR_RESOURCE_ID=$(az acr show --name "$ACR_NAME" --resource-group "$RG" --query id -o tsv)

# --registry-identity system : la Container App tire l'image avec sa managed
# identity système (aucun username/password). L'Az CLI tente aussi de créer
# le rôle AcrPull elle-même ; le bloc ci-dessous reste en filet de sécurité.
if az containerapp show --name "$APP_NAME" --resource-group "$RG" --query name -o tsv 2>/dev/null | grep -q .; then
    # La config registry (server + identity) est posée au create et persiste ;
    # az containerapp update n'expose pas ces paramètres.
    az containerapp update \
        --name "$APP_NAME" --resource-group "$RG" \
        --image "$IMAGE" \
        --set-env-vars "AUTH_MODE=managed_identity" \
        --set-env-vars "RUST_LOG=onduleowebapi=debug,tower_http=warn" \
        --output none
else
    az containerapp create \
        --name "$APP_NAME" --resource-group "$RG" \
        --environment "$ENV_NAME" \
        --image "$IMAGE" \
        --target-port 3000 \
        --ingress external \
        # --min-replicas 1 --max-replicas 3 \
        --registry-server "$ACR_LOGIN_SERVER" \
        --registry-identity system \
        --system-assigned \
        --env-vars "AUTH_MODE=managed_identity" \
        --output none
fi

echo "==> Rôle AcrPull pour la managed identity de ${APP_NAME}"
PRINCIPAL_ID=$(az containerapp show --name "$APP_NAME" --resource-group "$RG" --query identity.principalId -o tsv)
if [[ -z "$PRINCIPAL_ID" || "$PRINCIPAL_ID" == "null" ]]; then
    echo "Erreur : aucune managed identity système trouvée sur ${APP_NAME}" >&2
    exit 1
fi
if ! az role assignment list --assignee-object-id "$PRINCIPAL_ID" --scope "$ACR_RESOURCE_ID" \
        --query "[?roleDefinitionName=='AcrPull']" -o tsv 2>/dev/null | grep -q .; then
    az role assignment create \
        --assignee-object-id "$PRINCIPAL_ID" \
        --assignee-principal-type ServicePrincipal \
        --role AcrPull \
        --scope "$ACR_RESOURCE_ID" \
        --output none
fi

APP_URL=$(az containerapp show --name "$APP_NAME" --resource-group "$RG" --query properties.configuration.ingress.fqdn -o tsv)

echo
echo "==> Déployé : https://${APP_URL}"
echo "    Note : la propagation du rôle AcrPull peut prendre 1-2 min. Si le premier"
echo "    déploiement échoue à tirer l'image, relancer le script une fois le délai passé."
echo
echo "==> Dernière étape manuelle : donner accès SQL à la managed identity."
echo "    Se connecter à ${SQL_SERVER}.database.windows.net / ${SQL_DB} et exécuter :"
echo
echo "    CREATE USER [${APP_NAME}] FROM EXTERNAL PROVIDER;"
echo "    ALTER ROLE db_datareader ADD MEMBER [${APP_NAME}];"
echo "    ALTER ROLE db_datawriter ADD MEMBER [${APP_NAME}];"

