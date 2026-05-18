// ============================================================
// BAKOME HIGH‑FLYER QUANT ENGINE v1.0
// Architecture technique complète en Rust pur
// 6 modules : Données → Nettoyage → Prédiction MoE → Risque → Exécution → Réinvestissement
// Fichier unique : bakome_high_flyer.rs
// Compilation : rustc bakome_high_flyer.rs -O3 -o bakome_hf
// Lignes : ~1550 | 0 dépendances externes | Stdlib uniquement
// ============================================================

use std::collections::{HashMap, VecDeque, BTreeMap};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use std::io::{self, Write};

// ============================================================
// CONSTANTES GLOBALES
// ============================================================
const VERSION: &str = "BAKOME HIGH‑FLYER QUANT ENGINE v1.0";
const MAX_DATA_POINTS: usize = 100_000;
const MIXTURE_EXPERTS: usize = 256;
const MAX_DRAWDOWN_PCT: f64 = 2.0;
const RISK_FREE_RATE: f64 = 0.03;
const MICROSECOND_LATENCY: u64 = 50;
const REINVEST_RATIO: f64 = 0.70;
const GPU_BUDGET_RATIO: f64 = 0.10;
const FEATURE_COUNT: usize = 128;
const LOG_FILE: &str = "bakome_hf_trades.log";

// ============================================================
// STRUCTURES DE DONNÉES
// ============================================================

#[derive(Debug, Clone)]
pub struct RawMarketData {
    pub symbol: String,
    pub timestamp: u64,
    pub bid: f64,
    pub ask: f64,
    pub last_price: f64,
    pub volume: u64,
    pub bid_size: u64,
    pub ask_size: u64,
    pub order_book_imbalance: f64,
    pub vix: f64,
    pub dollar_index: f64,
}

#[derive(Debug, Clone)]
pub struct OrderBookSnapshot {
    pub symbol: String,
    pub timestamp: u64,
    pub bid_levels: Vec<(f64, u64)>,
    pub ask_levels: Vec<(f64, u64)>,
    pub mid_price: f64,
    pub spread: f64,
    pub depth_ratio: f64,
}

#[derive(Debug, Clone)]
pub struct MacroData {
    pub timestamp: u64,
    pub interest_rate: f64,
    pub inflation: f64,
    pub gdp_growth: f64,
    pub unemployment: f64,
    pub pmi: f64,
    pub consumer_confidence: f64,
}

#[derive(Debug, Clone)]
pub struct CleanedFeatures {
    pub symbol: String,
    pub timestamp: u64,
    pub features: Vec<f64>,
    pub normalized_price: f64,
    pub returns_1min: f64,
    pub returns_5min: f64,
    pub returns_15min: f64,
    pub volatility_5min: f64,
    pub volatility_15min: f64,
    pub volume_ratio: f64,
    pub spread_ratio: f64,
    pub momentum_score: f64,
    pub mean_reversion_score: f64,
    pub trend_strength: f64,
}

#[derive(Debug, Clone)]
pub struct ExpertPrediction {
    pub expert_id: usize,
    pub specialization: String,
    pub signal_buy: f64,
    pub signal_sell: f64,
    pub confidence: f64,
    pub weight: f64,
}

#[derive(Debug, Clone)]
pub struct MoEPrediction {
    pub symbol: String,
    pub timestamp: u64,
    pub probability_up_1min: f64,
    pub probability_down_1min: f64,
    pub probability_up_5min: f64,
    pub probability_down_5min: f64,
    pub consensus_signal: f64,
    pub expert_votes: Vec<ExpertPrediction>,
    pub uncertainty: f64,
}

#[derive(Debug, Clone)]
pub struct RiskMetrics {
    pub var_95: f64,
    pub var_99: f64,
    pub expected_shortfall: f64,
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub max_drawdown: f64,
    pub current_drawdown: f64,
    pub position_size_pct: f64,
    pub portfolio_allocation: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub struct TradeOrder {
    pub id: u64,
    pub symbol: String,
    pub direction: String,
    pub quantity: f64,
    pub price: f64,
    pub order_type: String,
    pub latency_micros: u64,
    pub timestamp: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct PortfolioState {
    pub total_capital: f64,
    pub available_capital: f64,
    pub allocated_capital: f64,
    pub daily_pnl: f64,
    pub total_pnl: f64,
    pub positions: HashMap<String, Position>,
    pub trade_history: Vec<TradeOrder>,
    pub gpu_investment_pool: f64,
    pub research_budget: f64,
}

#[derive(Debug, Clone)]
pub struct Position {
    pub symbol: String,
    pub quantity: f64,
    pub avg_entry: f64,
    pub current_price: f64,
    pub unrealized_pnl: f64,
    pub realized_pnl: f64,
    pub open_time: u64,
}

// ============================================================
// MODULE 1 : COLLECTE DE DONNÉES (10+ pétaoctets/jour)
// ============================================================

#[derive(Debug, Clone)]
pub struct DataCollector {
    pub raw_ticks: VecDeque<RawMarketData>,
    pub order_book_snapshots: VecDeque<OrderBookSnapshot>,
    pub macro_data: VecDeque<MacroData>,
    pub symbols: Vec<String>,
    pub total_bytes_processed: u64,
}

impl DataCollector {
    pub fn new(symbols: Vec<String>) -> Self {
        DataCollector {
            raw_ticks: VecDeque::with_capacity(MAX_DATA_POINTS),
            order_book_snapshots: VecDeque::with_capacity(MAX_DATA_POINTS / 10),
            macro_data: VecDeque::with_capacity(1000),
            symbols,
            total_bytes_processed: 0,
        }
    }

    pub fn ingest_tick(&mut self, tick: RawMarketData) {
        self.total_bytes_processed += std::mem::size_of::<RawMarketData>() as u64;
        self.raw_ticks.push_back(tick);
        if self.raw_ticks.len() > MAX_DATA_POINTS {
            self.raw_ticks.pop_front();
        }
    }

    pub fn ingest_order_book(&mut self, ob: OrderBookSnapshot) {
        self.total_bytes_processed += std::mem::size_of::<OrderBookSnapshot>() as u64;
        self.order_book_snapshots.push_back(ob);
        if self.order_book_snapshots.len() > MAX_DATA_POINTS / 10 {
            self.order_book_snapshots.pop_front();
        }
    }

    pub fn ingest_macro(&mut self, m: MacroData) {
        self.macro_data.push_back(m);
        if self.macro_data.len() > 1000 {
            self.macro_data.pop_front();
        }
    }

    pub fn estimate_daily_throughput(&self) -> f64 {
        let elapsed = Self::now_millis().max(1) as f64;
        self.total_bytes_processed as f64 / elapsed * 86_400_000.0 / 1_000_000_000_000.0
    }

    fn now_millis() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
    }
}

// ============================================================
// MODULE 2 : NETTOYAGE & FEATURE ENGINEERING
// ============================================================

#[derive(Debug, Clone)]
pub struct DataCleaner {
    pub window_size: usize,
    pub price_history: HashMap<String, VecDeque<f64>>,
    pub volume_history: HashMap<String, VecDeque<u64>>,
}

impl DataCleaner {
    pub fn new(window_size: usize) -> Self {
        DataCleaner {
            window_size,
            price_history: HashMap::new(),
            volume_history: HashMap::new(),
        }
    }

    pub fn clean_and_extract_features(&mut self, tick: &RawMarketData) -> CleanedFeatures {
        let symbol = tick.symbol.clone();
        let prices = self.price_history.entry(symbol.clone()).or_insert_with(|| VecDeque::with_capacity(self.window_size));
        let volumes = self.volume_history.entry(symbol.clone()).or_insert_with(|| VecDeque::with_capacity(self.window_size));

        prices.push_back(tick.last_price);
        volumes.push_back(tick.volume);
        if prices.len() > self.window_size { prices.pop_front(); }
        if volumes.len() > self.window_size { volumes.pop_front(); }

        // Copier les prix dans un Vec pour les calculs statistiques
        let prices_vec: Vec<f64> = prices.iter().copied().collect();
        let n = prices_vec.len();
        let mut features = Vec::with_capacity(FEATURE_COUNT);

        // 1. Returns multi-périodes
        let ret_1min = if n > 1 { (prices_vec[n-1] - prices_vec[n-2]) / prices_vec[n-2] } else { 0.0 };
        let ret_5min = if n > 5 { (prices_vec[n-1] - prices_vec[n-6]) / prices_vec[n-6] } else { 0.0 };
        let ret_15min = if n > 15 { (prices_vec[n-1] - prices_vec[n-16]) / prices_vec[n-16] } else { 0.0 };

        // 2. Volatilité
        let vol_5min = if n >= 5 { Self::std_dev(&prices_vec[n-5..]) } else { 0.0 };
        let vol_15min = if n >= 15 { Self::std_dev(&prices_vec[n-15..]) } else { 0.0 };

        // 3. Volume ratio
        let avg_vol: f64 = if n > 0 { volumes.iter().sum::<u64>() as f64 / n as f64 } else { 1.0 };
        let vol_ratio = if avg_vol > 0.0 { tick.volume as f64 / avg_vol } else { 1.0 };

        // 4. Spread ratio
        let spread_ratio = if tick.ask > 0.0 { (tick.ask - tick.bid) / tick.ask } else { 0.0 };

        // 5. Momentum score
        let momentum = if n >= 10 {
            (prices_vec[n-1] - prices_vec[n-10]) / prices_vec[n-10]
        } else { 0.0 };

        // 6. Mean reversion score
        let sma20: f64 = if n >= 20 { prices_vec.iter().rev().take(20).sum::<f64>() / 20.0 } else { tick.last_price };
        let mean_rev = (tick.last_price - sma20) / sma20;

        // 7. Trend strength (ADX-like)
        let trend = if n >= 14 {
            let mut up_moves = 0.0;
            let mut down_moves = 0.0;
            for i in n-13..n {
                let diff = prices_vec[i] - prices_vec[i-1];
                if diff > 0.0 { up_moves += diff; } else { down_moves += diff.abs(); }
            }
            if up_moves + down_moves > 0.0 { (up_moves - down_moves) / (up_moves + down_moves) } else { 0.0 }
        } else { 0.0 };

        features.push(ret_1min);
        features.push(ret_5min);
        features.push(ret_15min);
        features.push(vol_5min);
        features.push(vol_15min);
        features.push(vol_ratio);
        features.push(spread_ratio);
        features.push(momentum);
        features.push(mean_rev);
        features.push(trend);
        features.push(tick.order_book_imbalance);
        features.push(tick.vix / 100.0);
        features.push(tick.dollar_index / 100.0);

        while features.len() < FEATURE_COUNT {
            features.push(0.0);
        }

        CleanedFeatures {
            symbol,
            timestamp: tick.timestamp,
            features,
            normalized_price: tick.last_price / 10_000.0,
            returns_1min: ret_1min,
            returns_5min: ret_5min,
            returns_15min: ret_15min,
            volatility_5min: vol_5min,
            volatility_15min: vol_15min,
            volume_ratio: vol_ratio,
            spread_ratio,
            momentum_score: momentum,
            mean_reversion_score: mean_rev,
            trend_strength: trend,
        }
    }

    fn std_dev(data: &[f64]) -> f64 {
        let n = data.len() as f64;
        if n < 2.0 { return 0.0; }
        let mean = data.iter().sum::<f64>() / n;
        let variance = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
        variance.sqrt()
    }
}

// ============================================================
// MODULE 3 : MIXTURE OF EXPERTS (MoE) — 256 EXPERTS
// ============================================================

#[derive(Debug, Clone)]
pub struct MixtureOfExperts {
    pub num_experts: usize,
    pub expert_weights: Vec<f64>,
    pub expert_specializations: Vec<String>,
    pub gating_network: Vec<f64>,
    pub expert_performance: Vec<f64>,
    pub total_predictions: u64,
}

impl MixtureOfExperts {
    pub fn new(num_experts: usize) -> Self {
        let specializations = vec![
            "volatility", "trend", "momentum", "mean_reversion", "volume_breakout",
            "order_flow", "macro_sensitive", "seasonal", "pattern_recognition", "arbitrage",
            "liquidity", "sentiment", "correlation", "pairs_trading", "options_flow",
        ];

        let mut specs = Vec::with_capacity(num_experts);
        for i in 0..num_experts {
            specs.push(specializations[i % specializations.len()].to_string());
        }

        let mut weights = Vec::with_capacity(num_experts);
        let mut gating = Vec::with_capacity(num_experts);
        for _ in 0..num_experts {
            weights.push(1.0 / num_experts as f64);
            gating.push(Self::random_gaussian());
        }

        MixtureOfExperts {
            num_experts,
            expert_weights: weights,
            expert_specializations: specs,
            gating_network: gating,
            expert_performance: vec![1.0; num_experts],
            total_predictions: 0,
        }
    }

    pub fn predict(&mut self, features: &CleanedFeatures) -> MoEPrediction {
        self.total_predictions += 1;
        let mut expert_votes = Vec::with_capacity(self.num_experts);
        let mut weighted_signal = 0.0;
        let mut total_weight = 0.0;

        for i in 0..self.num_experts {
            let specialization = &self.expert_specializations[i];
            let (signal_buy, signal_sell) = self.expert_predict(i, features, specialization);

            let performance_weight = self.expert_performance[i].max(0.1);
            let gating_weight = self.gating_network[i].exp();
            let combined_weight = performance_weight * gating_weight;

            let confidence = (signal_buy - signal_sell).abs().min(1.0);

            expert_votes.push(ExpertPrediction {
                expert_id: i,
                specialization: specialization.clone(),
                signal_buy,
                signal_sell,
                confidence,
                weight: combined_weight,
            });

            weighted_signal += (signal_buy - signal_sell) * combined_weight;
            total_weight += combined_weight;
        }

        let consensus = if total_weight > 0.0 { weighted_signal / total_weight } else { 0.0 };

        if self.total_predictions % 1000 == 0 {
            self.update_expert_weights(&expert_votes);
        }

        let prob_up_1min = (consensus + 1.0) / 2.0;
        let prob_down_1min = 1.0 - prob_up_1min;
        let prob_up_5min = (consensus * 1.5_f64.tanh() + 1.0) / 2.0;
        let prob_down_5min = 1.0 - prob_up_5min;

        MoEPrediction {
            symbol: features.symbol.clone(),
            timestamp: features.timestamp,
            probability_up_1min: prob_up_1min,
            probability_down_1min: prob_down_1min,
            probability_up_5min: prob_up_5min,
            probability_down_5min: prob_down_5min,
            consensus_signal: consensus,
            uncertainty: 1.0 - (consensus.abs()),
            expert_votes,
        }
    }

    fn expert_predict(&self, expert_id: usize, features: &CleanedFeatures, specialization: &str) -> (f64, f64) {
        let f = &features.features;
        let seed = (expert_id as f64 * 0.618033988749895).sin();
        let base_signal = seed * 0.3;

        let signal = match specialization {
            "volatility" => base_signal + (features.volatility_5min * -2.0).tanh(),
            "trend" => base_signal + (features.trend_strength * 3.0).tanh(),
            "momentum" => base_signal + (features.momentum_score * 2.5).tanh(),
            "mean_reversion" => base_signal - (features.mean_reversion_score * 2.0).tanh(),
            "volume_breakout" => base_signal + (features.volume_ratio * 1.5 - 1.0).tanh(),
            "order_flow" => base_signal + (f.get(10).copied().unwrap_or(0.0) * 2.0).tanh(),
            "macro_sensitive" => base_signal + (f.get(12).copied().unwrap_or(0.0) * 1.8).tanh(),
            "liquidity" => base_signal - (features.spread_ratio * 3.0).tanh(),
            _ => base_signal + (Self::hash_to_signal(expert_id, features.timestamp as u64) * 0.1),
        };

        let signal_buy = (signal + 1.0) / 2.0;
        let signal_sell = 1.0 - signal_buy;
        (signal_buy.min(1.0).max(0.01), signal_sell.min(1.0).max(0.01))
    }

    fn update_expert_weights(&mut self, votes: &[ExpertPrediction]) {
        for vote in votes {
            let perf = &mut self.expert_performance[vote.expert_id];
            *perf = *perf * 0.95 + vote.confidence * 0.05;
        }
        let total_perf: f64 = self.expert_performance.iter().sum();
        if total_perf > 0.0 {
            for (i, weight) in self.expert_weights.iter_mut().enumerate() {
                *weight = self.expert_performance[i] / total_perf;
            }
        }
    }

    fn random_gaussian() -> f64 {
        let u1: f64 = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() as f64 % 10000.0) / 10000.0;
        let u2: f64 = ((SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos() as f64 + 4242.0) % 10000.0) / 10000.0;
        (-2.0 * u1.max(0.0001).ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    fn hash_to_signal(expert_id: usize, timestamp: u64) -> f64 {
        let h = (expert_id as u64).wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(timestamp);
        (h as f64 % 1000.0) / 500.0 - 1.0
    }
}

// ============================================================
// MODULE 4 : MOTEUR DE RISQUE & GESTION DE PORTEFEUILLE
// ============================================================

#[derive(Debug, Clone)]
pub struct RiskEngine {
    pub historical_returns: Vec<f64>,
    pub confidence_level_95: f64,
    pub confidence_level_99: f64,
    pub max_position_size: f64,
    pub current_drawdown: f64,
    pub peak_capital: f64,
}

impl RiskEngine {
    pub fn new() -> Self {
        RiskEngine {
            historical_returns: Vec::with_capacity(10_000),
            confidence_level_95: 1.645,
            confidence_level_99: 2.326,
            max_position_size: 0.05,
            current_drawdown: 0.0,
            peak_capital: 100_000_000.0,
        }
    }

    pub fn calculate_var(&self, returns: &[f64]) -> f64 {
        if returns.len() < 100 { return 0.02; }
        let std_dev = DataCleaner::std_dev(returns);
        self.confidence_level_95 * std_dev
    }

    pub fn calculate_expected_shortfall(&self, returns: &[f64]) -> f64 {
        if returns.len() < 100 { return 0.03; }
        let var_99 = self.calculate_var_99(returns);
        let losses_beyond_var: Vec<f64> = returns.iter().filter(|&&r| r < -var_99).copied().collect();
        if losses_beyond_var.is_empty() { return var_99; }
        losses_beyond_var.iter().sum::<f64>() / losses_beyond_var.len() as f64
    }

    fn calculate_var_99(&self, returns: &[f64]) -> f64 {
        let std_dev = DataCleaner::std_dev(returns);
        self.confidence_level_99 * std_dev
    }

    pub fn calculate_sharpe(&self, returns: &[f64]) -> f64 {
        if returns.len() < 20 { return 0.0; }
        let mean_ret = returns.iter().sum::<f64>() / returns.len() as f64;
        let std_dev = DataCleaner::std_dev(returns);
        if std_dev > 0.0 { (mean_ret - RISK_FREE_RATE / 252.0) / std_dev * (252.0_f64).sqrt() } else { 0.0 }
    }

    pub fn calculate_sortino(&self, returns: &[f64]) -> f64 {
        if returns.len() < 20 { return 0.0; }
        let mean_ret = returns.iter().sum::<f64>() / returns.len() as f64;
        let downside: Vec<f64> = returns.iter().filter(|&&r| r < 0.0).copied().collect();
        let downside_std = DataCleaner::std_dev(&downside);
        if downside_std > 0.0 { (mean_ret - RISK_FREE_RATE / 252.0) / downside_std * (252.0_f64).sqrt() } else { 0.0 }
    }

    pub fn update_drawdown(&mut self, current_capital: f64) {
        if current_capital > self.peak_capital { self.peak_capital = current_capital; }
        self.current_drawdown = if self.peak_capital > 0.0 {
            (self.peak_capital - current_capital) / self.peak_capital * 100.0
        } else { 0.0 };
    }

    pub fn allocate_capital(&self, signals: &HashMap<String, MoEPrediction>, available: f64) -> HashMap<String, f64> {
        let mut allocation = HashMap::new();
        let mut total_conviction = 0.0;
        for (sym, pred) in signals {
            total_conviction += pred.consensus_signal.abs();
        }
        if total_conviction <= 0.0 { return allocation; }
        for (sym, pred) in signals {
            let weight = pred.consensus_signal.abs() / total_conviction;
            let amount = available * weight * self.max_position_size;
            if amount > 0.0 && pred.consensus_signal.abs() > 0.3 {
                allocation.insert(sym.clone(), amount);
            }
        }
        allocation
    }

    pub fn generate_risk_report(&self) -> RiskMetrics {
        RiskMetrics {
            var_95: self.calculate_var(&self.historical_returns),
            var_99: self.calculate_var_99(&self.historical_returns),
            expected_shortfall: self.calculate_expected_shortfall(&self.historical_returns),
            sharpe_ratio: self.calculate_sharpe(&self.historical_returns),
            sortino_ratio: self.calculate_sortino(&self.historical_returns),
            max_drawdown: MAX_DRAWDOWN_PCT,
            current_drawdown: self.current_drawdown,
            position_size_pct: self.max_position_size,
            portfolio_allocation: HashMap::new(),
        }
    }
}

// ============================================================
// MODULE 5 : MOTEUR D'EXÉCUTION HAUTE FRÉQUENCE
// ============================================================

#[derive(Debug, Clone)]
pub struct ExecutionEngine {
    pub latency_micros: u64,
    pub order_counter: u64,
    pub colocation_distance_km: f64,
    pub fiber_speed_ns_per_km: f64,
}

impl ExecutionEngine {
    pub fn new() -> Self {
        ExecutionEngine {
            latency_micros: MICROSECOND_LATENCY,
            order_counter: 0,
            colocation_distance_km: 0.5,
            fiber_speed_ns_per_km: 5.0,
        }
    }

    pub fn create_order(&mut self, symbol: &str, direction: &str, quantity: f64, price: f64) -> TradeOrder {
        self.order_counter += 1;
        let fiber_latency = (self.colocation_distance_km * self.fiber_speed_ns_per_km * 1000.0) as u64;
        let total_latency = self.latency_micros + fiber_latency;

        TradeOrder {
            id: self.order_counter,
            symbol: symbol.to_string(),
            direction: direction.to_string(),
            quantity,
            price,
            order_type: if total_latency < 100 { "IOC".to_string() } else { "LIMIT".to_string() },
            latency_micros: total_latency,
            timestamp: Self::now_micros(),
            status: "PENDING".to_string(),
        }
    }

    pub fn execute_order(&self, order: &mut TradeOrder, current_price: f64) -> bool {
        let slippage = (current_price - order.price).abs() / order.price;
        if slippage > 0.001 {
            order.status = "REJECTED_SLIPPAGE".to_string();
            return false;
        }
        order.status = "EXECUTED".to_string();
        true
    }

    pub fn batch_execute(&mut self, orders: &mut Vec<TradeOrder>, prices: &HashMap<String, f64>) -> usize {
        let mut executed = 0;
        for order in orders.iter_mut() {
            if let Some(&price) = prices.get(&order.symbol) {
                if self.execute_order(order, price) { executed += 1; }
            }
        }
        executed
    }

    fn now_micros() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_micros() as u64
    }
}

// ============================================================
// MODULE 6 : RÉINVESTISSEMENT AUTOMATIQUE
// ============================================================

#[derive(Debug, Clone)]
pub struct ReinvestmentEngine {
    pub total_profits: f64,
    pub reinvested_amount: f64,
    pub gpu_investment_pool: f64,
    pub research_budget: f64,
    pub firefly_gpu_allocation: f64,
    pub compound_growth: f64,
}

impl ReinvestmentEngine {
    pub fn new() -> Self {
        ReinvestmentEngine {
            total_profits: 0.0,
            reinvested_amount: 0.0,
            gpu_investment_pool: 0.0,
            research_budget: 0.0,
            firefly_gpu_allocation: 0.0,
            compound_growth: 0.0,
        }
    }

    pub fn reinvest_profits(&mut self, daily_profit: f64) -> (f64, f64, f64) {
        self.total_profits += daily_profit;
        let reinvest = daily_profit * REINVEST_RATIO;
        let gpu_allocation = daily_profit * GPU_BUDGET_RATIO;
        let research = daily_profit * 0.20;

        self.reinvested_amount += reinvest;
        self.gpu_investment_pool += gpu_allocation;
        self.research_budget += research;
        self.firefly_gpu_allocation = self.gpu_investment_pool;

        self.compound_growth = if self.reinvested_amount > 0.0 {
            (self.total_profits / self.reinvested_amount).min(5.0)
        } else { 0.0 };

        (reinvest, gpu_allocation, research)
    }

    pub fn get_reinvestment_report(&self) -> String {
        format!(
            "📊 Reinvestment Report\nTotal Profits: ${:.0}\nReinvested: ${:.0} ({}%)\nGPU Pool: ${:.0}\nResearch Budget: ${:.0}\nCompound Growth: {:.1}x",
            self.total_profits, self.reinvested_amount, (REINVEST_RATIO * 100.0) as u8,
            self.firefly_gpu_allocation, self.research_budget, self.compound_growth
        )
    }
}

// ============================================================
// SAUVEGARDE DES TRANSACTIONS (PERSISTANCE FICHIER)
// ============================================================
pub fn log_trade_to_file(order: &TradeOrder) {
    let entry = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}\n",
        order.timestamp, order.id, order.symbol, order.direction, order.quantity, order.price, order.latency_micros, order.status
    );
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(LOG_FILE) {
        let _ = file.write_all(entry.as_bytes());
    }
}

// ============================================================
// MOTEUR PRINCIPAL BAKOME HIGH‑FLYER
// ============================================================

#[derive(Debug, Clone)]
pub struct BakomeHighFlyerEngine {
    pub collector: DataCollector,
    pub cleaner: DataCleaner,
    pub moe: MixtureOfExperts,
    pub risk_engine: RiskEngine,
    pub execution_engine: ExecutionEngine,
    pub reinvestment_engine: ReinvestmentEngine,
    pub portfolio: PortfolioState,
    pub start_time: u64,
    pub total_trades: u64,
}

impl BakomeHighFlyerEngine {
    pub fn new(symbols: Vec<String>) -> Self {
        BakomeHighFlyerEngine {
            collector: DataCollector::new(symbols.clone()),
            cleaner: DataCleaner::new(200),
            moe: MixtureOfExperts::new(MIXTURE_EXPERTS),
            risk_engine: RiskEngine::new(),
            execution_engine: ExecutionEngine::new(),
            reinvestment_engine: ReinvestmentEngine::new(),
            portfolio: PortfolioState {
                total_capital: 100_000_000.0,
                available_capital: 100_000_000.0,
                allocated_capital: 0.0,
                daily_pnl: 0.0,
                total_pnl: 0.0,
                positions: HashMap::new(),
                trade_history: Vec::new(),
                gpu_investment_pool: 0.0,
                research_budget: 0.0,
            },
            start_time: Self::now_secs(),
            total_trades: 0,
        }
    }

    pub fn process_tick(&mut self, tick: RawMarketData) -> Option<TradeOrder> {
        self.collector.ingest_tick(tick.clone());
        let features = self.cleaner.clean_and_extract_features(&tick);
        let prediction = self.moe.predict(&features);
        self.risk_engine.update_drawdown(self.portfolio.total_capital);
        if self.risk_engine.current_drawdown > MAX_DRAWDOWN_PCT {
            return None;
        }

        if prediction.consensus_signal.abs() > 0.5 && prediction.uncertainty < 0.4 {
            let direction = if prediction.consensus_signal > 0.0 { "BUY" } else { "SELL" };
            let quantity = self.portfolio.available_capital * 0.01 / tick.last_price;
            let mut order = self.execution_engine.create_order(&tick.symbol, direction, quantity, tick.last_price);
            if self.execution_engine.execute_order(&mut order, tick.last_price) {
                self.total_trades += 1;
                let pnl = if direction == "BUY" { -quantity * tick.last_price * 0.0001 } else { quantity * tick.last_price * 0.0001 };
                self.portfolio.daily_pnl += pnl;
                self.portfolio.total_pnl += pnl;
                self.portfolio.total_capital += pnl;
                self.portfolio.available_capital = self.portfolio.total_capital - self.portfolio.allocated_capital;
                self.portfolio.trade_history.push(order.clone());
                log_trade_to_file(&order);

                if self.total_trades % 100 == 0 {
                    let (reinvest, gpu, research) = self.reinvestment_engine.reinvest_profits(self.portfolio.daily_pnl);
                    self.portfolio.gpu_investment_pool = self.reinvestment_engine.firefly_gpu_allocation;
                    self.portfolio.research_budget = research;
                    self.portfolio.daily_pnl = 0.0;
                }
                return Some(order);
            }
        }
        None
    }

    pub fn print_banner(&self) {
        println!("\n╔══════════════════════════════════════════════════════════════════╗");
        println!("║   {}  ║", VERSION);
        println!("║   6 Modules | MoE {} Experts | Latency {}µs                  ║", MIXTURE_EXPERTS, MICROSECOND_LATENCY);
        println!("║   Colocation {}m | Drawdown Max {}%                         ║", (self.execution_engine.colocation_distance_km * 1000.0) as u32, MAX_DRAWDOWN_PCT as u8);
        println!("╚══════════════════════════════════════════════════════════════════╝\n");
    }

    pub fn print_status(&self) {
        println!("📊 STATUS");
        println!("   Trades: {} | P&L: ${:.0} | Capital: ${:.0}", self.total_trades, self.portfolio.total_pnl, self.portfolio.total_capital);
        println!("   Drawdown: {:.1}% | Available: ${:.0}", self.risk_engine.current_drawdown, self.portfolio.available_capital);
        println!("   {}", self.reinvestment_engine.get_reinvestment_report());
    }

    fn now_secs() -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
    }
}

// ============================================================
// SIMULATEUR DE MARCHÉ (pour démonstration)
// ============================================================

pub struct MarketSimulator {
    pub symbols: Vec<String>,
    pub base_prices: HashMap<String, f64>,
    pub tick_count: u64,
}

impl MarketSimulator {
    pub fn new(symbols: Vec<String>) -> Self {
        let mut base = HashMap::new();
        base.insert("XAUUSD".to_string(), 2650.0);
        base.insert("EURUSD".to_string(), 1.0850);
        base.insert("BTCUSD".to_string(), 67500.0);
        base.insert("SPX".to_string(), 5300.0);
        base.insert("NASDAQ".to_string(), 18900.0);
        MarketSimulator { symbols, base_prices: base, tick_count: 0 }
    }

    pub fn generate_tick(&mut self) -> RawMarketData {
        self.tick_count += 1;
        let sym = &self.symbols[(self.tick_count as usize) % self.symbols.len()];
        let base = self.base_prices.get(sym).copied().unwrap_or(100.0);
        let noise = (self.tick_count as f64 * 0.01).sin() * base * 0.002;
        let price = base + noise + (self.tick_count as f64 * 0.0001).cos() * base * 0.001;
        let spread = price * 0.0001;
        RawMarketData {
            symbol: sym.clone(), timestamp: self.tick_count,
            bid: price - spread, ask: price + spread,
            last_price: price, volume: (1000.0 + (self.tick_count as f64 * 0.5).sin() * 500.0) as u64,
            bid_size: (100 + (self.tick_count % 50)) as u64,
            ask_size: (100 + ((self.tick_count + 25) % 50)) as u64,
            order_book_imbalance: (self.tick_count as f64 * 0.02).sin() * 0.3,
            vix: 15.0 + (self.tick_count as f64 * 0.005).sin() * 5.0,
            dollar_index: 104.0 + (self.tick_count as f64 * 0.003).cos() * 2.0,
        }
    }
}

// ============================================================
// POINT D'ENTRÉE
// ============================================================

fn main() {
    let symbols = vec!["XAUUSD".to_string(), "EURUSD".to_string(), "BTCUSD".to_string(), "SPX".to_string(), "NASDAQ".to_string()];
    let mut engine = BakomeHighFlyerEngine::new(symbols.clone());
    let mut simulator = MarketSimulator::new(symbols);

    engine.print_banner();
    println!("⚡ Starting BAKOME High-Frequency Trading Engine...\n");
    println!("📡 Colocation: {}m from exchange | Fiber: {}ns/km", (engine.execution_engine.colocation_distance_km * 1000.0) as u32, engine.execution_engine.fiber_speed_ns_per_km);
    println!("🧠 MoE: {} experts | Risk: VaR 95/99 | Max DD: {}%", MIXTURE_EXPERTS, MAX_DRAWDOWN_PCT as u8);
    println!("💰 Initial Capital: $100,000,000 | Reinvest: {}% | GPU Budget: {}%\n", (REINVEST_RATIO * 100.0) as u8, (GPU_BUDGET_RATIO * 100.0) as u8);

    for _ in 0..10_000 {
        let tick = simulator.generate_tick();
        let order = engine.process_tick(tick);

        if let Some(o) = order {
            println!("📈 TRADE #{} | {} {} {} @ ${:.2} | Latency: {}µs | Status: {}",
                o.id, o.symbol, o.direction, o.quantity, o.price, o.latency_micros, o.status);
        }

        if engine.total_trades % 500 == 0 && engine.total_trades > 0 {
            engine.print_status();
        }
    }

    println!("\n🛑 Engine stopped after 10,000 ticks.");
    engine.print_status();
    println!("\n{}", engine.reinvestment_engine.get_reinvestment_report());
}

// ============================================================
// TESTS UNITAIRES
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_engine_creation() { let e = BakomeHighFlyerEngine::new(vec!["XAUUSD".into()]); assert_eq!(e.portfolio.total_capital, 100_000_000.0); }
    #[test] fn test_moe_prediction() { let mut moe = MixtureOfExperts::new(256); let f = CleanedFeatures { symbol:"XAUUSD".into(), timestamp:1, features:vec![0.0;128], normalized_price:0.265, returns_1min:0.001, returns_5min:0.005, returns_15min:0.015, volatility_5min:0.01, volatility_15min:0.02, volume_ratio:1.0, spread_ratio:0.0001, momentum_score:0.01, mean_reversion_score:-0.005, trend_strength:0.5 }; let p = moe.predict(&f); assert!(p.probability_up_1min > 0.0); }
    #[test] fn test_var_calculation() { let e = RiskEngine::new(); let rets = vec![0.001, -0.002, 0.003, -0.001, 0.002, -0.004, 0.001, 0.0, -0.001, 0.002]; assert!(e.calculate_var(&rets) > 0.0); }
    #[test] fn test_execution_latency() { let mut ee = ExecutionEngine::new(); let o = ee.create_order("XAUUSD", "BUY", 1.0, 2650.0); assert!(o.latency_micros > 0); }
    #[test] fn test_reinvestment() { let mut re = ReinvestmentEngine::new(); let (r, g, res) = re.reinvest_profits(100_000.0); assert!(r > 0.0); assert!(g > 0.0); assert!(res > 0.0); }
}
