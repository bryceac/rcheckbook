use jiff::{ civil::Date, ToSpan };
use std::mem;

pub struct DateRange {
    from_date: Date,
    to_date: Date
}

impl Iterator for DateRange {
    type Item = Date;


    
    fn next(&mut self) -> Option<Self::Item> {
        if self.from_date <= self.to_date {
            let next = self.from_date + 1.days();
            Some(mem::replace(&mut self.from_date, next))
        } else {
            None
        }
    }
}

impl DateRange {
    pub fn from(f: Date, t: Date) -> Self {
        Self {
            from_date: f,
            to_date: t
        }
    }

    pub fn contains(&self, date: Date) -> bool {
        /* let from_date = self.from_date;
        let to_datetime = self.to_date;
        let query_datetime = date; */
        if date >= self.from_date && date <= self.to_date {
            true
        } else {
            false
        }
    }
}