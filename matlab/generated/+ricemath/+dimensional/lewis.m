function out = lewis(varargin)
% LEWIS Call the C lewis function.
% Usage: out = ricemath.dimensional.lewis(alpha, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('lewis', varargin{:});
end
