function out = repeating_by_preference(varargin)
% REPEATING_BY_PREFERENCE Call the C repeating_by_preference function.
% Usage: out = ricemath.dimensional.repeating_by_preference(vars, order)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('repeating_by_preference', varargin{:});
end
