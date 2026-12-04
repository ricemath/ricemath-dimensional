function out = pi_value(varargin)
% PI_VALUE Call the C pi_value function.
% Usage: out = ricemath.dimensional.pi_value(group, values)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('pi_value', varargin{:});
end
