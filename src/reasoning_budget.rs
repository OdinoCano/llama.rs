#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReasoningBudgetState {
    Idle,
    Counting,
    Forcing,
    WaitingUtf8,
    Done,
}

#[derive(Debug, Clone)]
pub struct ReasoningBudget {
    pub state: ReasoningBudgetState,
    pub budget: i32,
    pub start_tokens: Vec<i32>,
    pub end_tokens: Vec<i32>,
    pub forced_tokens: Vec<i32>,
}

impl ReasoningBudget {
    pub fn new(budget: i32) -> Self {
        Self {
            state: ReasoningBudgetState::Idle,
            budget,
            start_tokens: Vec::new(),
            end_tokens: Vec::new(),
            forced_tokens: Vec::new(),
        }
    }
    
    pub fn with_start_tokens(mut self, tokens: Vec<i32>) -> Self {
        self.start_tokens = tokens;
        self
    }
    
    pub fn with_end_tokens(mut self, tokens: Vec<i32>) -> Self {
        self.end_tokens = tokens;
        self
    }
    
    pub fn with_forced_tokens(mut self, tokens: Vec<i32>) -> Self {
        self.forced_tokens = tokens;
        self
    }
    
    pub fn get_state(&self) -> ReasoningBudgetState {
        self.state
    }
    
    pub fn reset(&mut self) {
        self.state = ReasoningBudgetState::Idle;
    }
}

impl Default for ReasoningBudget {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reasoning_budget_new() {
        let budget = ReasoningBudget::new(100);
        assert_eq!(budget.budget, 100);
        assert_eq!(budget.state, ReasoningBudgetState::Idle);
    }

    #[test]
    fn test_reasoning_budget_with_tokens() {
        let budget = ReasoningBudget::new(100)
            .with_start_tokens(vec![1, 2])
            .with_end_tokens(vec![3, 4]);
        
        assert_eq!(budget.start_tokens, vec![1, 2]);
        assert_eq!(budget.end_tokens, vec![3, 4]);
    }

    #[test]
    fn test_reasoning_budget_reset() {
        let mut budget = ReasoningBudget::new(100);
        budget.state = ReasoningBudgetState::Counting;
        budget.reset();
        assert_eq!(budget.state, ReasoningBudgetState::Idle);
    }

    #[test]
    fn test_state_values() {
        assert_eq!(ReasoningBudgetState::Idle as i32, 0);
        assert_eq!(ReasoningBudgetState::Counting as i32, 1);
        assert_eq!(ReasoningBudgetState::Forcing as i32, 2);
        assert_eq!(ReasoningBudgetState::WaitingUtf8 as i32, 3);
        assert_eq!(ReasoningBudgetState::Done as i32, 4);
    }
}