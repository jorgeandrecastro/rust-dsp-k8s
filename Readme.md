🚀 Rust DSP Monitoring Stack on Kubernetes
Ce projet déploie un moteur de traitement de signal numérique (DSP) haute performance écrit en Rust, orchestré par Kubernetes et surveillé en temps réel par la Prometheus Stack.

🏗️ Architecture du Système
Le projet repose sur quatre piliers technologiques :

Moteur DSP (Rust) : Génère un signal sinusoïdal filtré (LPF) et expose des métriques via un serveur web interne sur le port 9898.

Orchestration (Kubernetes/Kind) : Gère le cycle de vie de l'application, sa résilience et son exposition réseau via un Service.

Observabilité (Prometheus) : Scrape les données toutes les 5 secondes pour capturer la précision du signal.

Visualisation (Grafana) : Affiche l'onde DSP en temps réel avec une interpolation lisse.

🛠️ Composants Techniques
1. Déploiement & Réseau
Pod : Conteneurise l'application Rust avec des limites de ressources CPU (200m) et Mémoire (128Mi).

Service : Agit comme un Load Balancer interne, redirigeant le trafic du port 80 vers le port 9898.

ServiceMonitor : Configure automatiquement Prometheus pour surveiller l'application dans le namespace default.

2. Auto-Scaling (HPA)
Le système est "élastique" :

Cible : 50% d'utilisation CPU.

Capacité : Passage automatique de 1 à 5 réplicas en cas de charge intense sur le calcul DSP.

🚦 Commandes de Pilotage
Accéder aux données brutes (Metrics)
Bash
kubectl port-forward svc/dsp-service 8080:80
# Aller sur http://localhost:8080/metrics
Accéder au Tableau de Bord (Grafana)
Bash
kubectl port-forward -n monitoring svc/monitor-grafana 3000:80
# Login: admin / [Ton mot de passe décodé]
Surveiller l'Auto-scaling
Bash
kubectl get hpa dsp-hpa -w
📊 Métriques Personnalisées
dsp_current_signal_value : La valeur instantanée de l'onde (Gauge).

dsp_samples_total : Le volume total de données traitées (Counter).

Note de fin de projet : Ce pipeline démontre une maîtrise complète du cycle de vie DevOps, allant du développement bas niveau (Rust) à l'infrastructure as code (Kubernetes).

# ==============================================================================
# RUST DSP K8S - CHEAT SHEET DES COMMANDES
# ==============================================================================

# 🛠️ 1. PRÉPARATION & DÉPLOIEMENT
# ------------------------------------------------------------------------------
# Build de l'image Docker (à faire dans le dossier du projet)
docker build -t rust-dsp-k8s:latest .

# Chargement de l'image dans le cluster Kind
kind load docker-image rust-dsp-k8s:latest

# Déploiement de toute l'infrastructure (App, Service, Monitor, HPA)
kubectl apply -f k8s-deploy.yaml

# 📈 2. CONFIGURATION DU MONITORING (Une seule fois)
# ------------------------------------------------------------------------------
# Installation du Metrics Server (nécessaire pour l'HPA)
kubectl apply -f https://github.com/kubernetes-sigs/metrics-server/releases/latest/download/components.yaml

# Patch de sécurité pour autoriser le Metrics Server sur Kind
kubectl patch deployment metrics-server -n kube-system --type='json' -p='[{"op": "add", "path": "/spec/template/spec/containers/0/args/-", "value": "--kubelet-insecure-tls"}]'

# 🌐 3. ACCÈS AUX INTERFACES (Tunnels)
# ------------------------------------------------------------------------------
# Accès à l'API Metrics du DSP (Port 8080 local -> 80 Service)
kubectl port-forward svc/dsp-service 8080:80

# Accès à Grafana (Port 3000 local)
kubectl port-forward -n monitoring svc/monitor-grafana 3000:80

# Récupérer le mot de passe Admin de Grafana
kubectl get secret -n monitoring monitor-grafana -o jsonpath="{.data.admin-password}" | base64 --decode ; echo

# 🔍 4. SURVEILLANCE & TESTS
# ------------------------------------------------------------------------------
# Voir l'état de l'Auto-scaling en temps réel
kubectl get hpa dsp-hpa -w

# Simuler une charge CPU (Stress Test) pour déclencher le scaling
while true; do curl -s http://localhost:8080/metrics > /dev/null; done

# Lister les pods pour voir les nouveaux réplicas créés
kubectl get pods -l app=dsp-worker

# 🧹 5. NETTOYAGE
# ------------------------------------------------------------------------------
# Supprimer l'application sans toucher au monitoring
kubectl delete -f k8s-deploy.yaml